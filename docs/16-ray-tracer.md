# Chapter 16 Reading the three layers of ray_tracer

> 日本語版はこちら → [第 16 章 ray_tracer の三層構造を読む](../docs_ja/16-ray-tracer.md)

[`rattle/examples/ray_tracer`](https://github.com/anthropics/rattle/blob/main/rattle/examples/ray_tracer/README.md) is an example where a fast ray tracer that runs on floating-point numbers is proved against a physical model over the real numbers. Rather than reading all of it, here you pick out **how it is put together to connect algorithm, specification and implementation**. In chapter 17 you build the same structure on a small example.

## 16.1 Three layers and two theorems

```
 ┌──────────────────────────────┐
 │ 1. equation: solution        │  the rendering equation: the "true value"
 │                              │  of each pixel (an integral over the reals)
 └──────────────▲───────────────┘
                │ theorem SpecConverges: the spec's expected value
                │ converges to the true value
 ┌──────────────┴───────────────┐
 │ 2. spec: picture             │  a nondeterministic path tracer over the
 │                              │  reals: the "set" of allowed images
 └──────────────▲───────────────┘
                │ theorem: the result of render ∈ picture
                │ (the ensures of each implementation)
 ┌──────────────┴───────────────┐
 │ 3. impl: render (plain/fast) │  Rattle programs with f64 / f32, SIMD,
 │                              │  BVH and threads
 └──────────────────────────────┘
```

| Layer | What it holds | Where |
|---|---|---|
| the equation | `gather`, `Solves`, `solution` | `equation/specs/Equation.antt` |
| the specification | `radiance`, `pixel`, `picture` | `optics/specs/Light.antt`, `Picture.antt`, `Solids.antt`, `May.antt` |
| the implementation | `render` | `plain/src/lib.rt`, `fast/src/lib.rt` |
| theorems linking equation and specification | `SpecConverges`, `PictureShowsEstimate` | `equation/specs/Limit.antt`, `Bias.antt` |
| theorems about the specification itself | `HitIsUnique`, `ShutRoomIsDark` and others | `theorems/specs/Lib.antt` |

## 16.2 How the crates are divided

```
optics/    the spec: types (Scene and so on) and the definition of allowed images  ← the vocabulary contracts refer to
equation/  the equation, and the theorem that the spec converges to it
theorems/  checks (theorems) that the spec means what was intended
lemmas/    lemmas for the proofs of the implementations (floating-point error and so on)
plain/     a straightforward implementation, and its proof
fast/      a fast implementation, and its proof
claim/     the claim about the whole program (main)
```

Note that **the specification crates don't depend on the implementations**. `plain` and `fast` both refer to `picture` in `optics` from their `ensures`, and they don't depend on each other.

There are also **crates that carry only theorems**, such as `theorems` and `equation`. `theorems/src/lib.rt` is this:

```rattle
#![total]

/// It does nothing, and builds only if each theorem is proved.
pub fn hold<level l>()
where
    l >= 1,
    logic l
    ensures {
        specs.AimIsExact × specs.HitIsFirst × specs.HitIsUnique × specs.BallIsQuadratic
        × ...
    }
{}
```

The theorems are listed in the `ensures` of a function that does nothing, and `proofs/Lib.antt` answers its one goal, `hold-returns`, with a tuple of the proofs of each theorem. That way "this crate built" means "every theorem was proved". (`<level l> where l >= 1, logic l` is there because propositions about real numbers live in `Type 1`.)

## 16.3 The specification is a set of allowed results

At the centre of the specification is `May`, which expresses nondeterminism (`optics/specs/May.antt`).

```antt
abbrev pub May {ℓ} : Type ℓ → Type (ℓ ⊔ 2)
May A = A → Type 1          -- a subset of A (a predicate)

abbrev pub ◌∈◌ ... 
a ∈ set = set a

abbrev pub only ...
only a b = a ≡ b             -- allows only that value

◌or◌ one other a = (a ∈ one) ⊎ (a ∈ other)   -- either will do
```

`May A` is a predicate saying which values of `A` are allowed: in other words, **a specification as a relation, from chapter 12**. In `do` notation, `x ← set` is "choose something from the set", and a line with no arrow is "a condition the choice must meet".

The specification has no algorithm for computing intersections. It writes only the condition "it hits at some `t`, and nothing blocks it before that", and on top of that it allows a tolerance ε, so floating-point rounding may swap a hit and a miss.

```antt
unfoldable pub Passes : Ray → Shape → (t : ℝ) → Type 1
Passes ray shape t = (s : ℝ) → (𝟘 < s) × (s < t) → ¬ (along ray s ∈ grown shape 𝟘)

unfoldable pub Touches : Ray → Shape → (t : ℝ) → Type 0
Touches ray shape t = (𝟘 < t) × (along ray t ∈ grown shape ε)
```

## 16.4 Implementations prove they are in the set

`render` in `plain/src/lib.rt`:

```rattle
pub fn render<level l>(scene: &Scene) -> Vec<Color>
where
    l >= 1,
    logic l
    ensures { result ∈ picture (1 ÷ 1_000_000_000) lines scene.now }
{
    let mut pixels = Vec::new();
    for at in 0..scene.width as u32 * scene.height as u32 {
        pixels.push(Tracer { scene }.pixel(at));
    }
    pixels
}
```

`result ∈ picture ...` is the claim "the result of this implementation is one of the images the specification allows". `plain` is an implementation that **copies the specification's functions one by one**, and the contract of each function refers to the matching function of the specification.

```rattle
pub(crate) fn pixel(self, at: u32) -> Color
    requires { at < self.scene.now.width * self.scene.now.height }
    ensures { result ∈ spec.pixel ε self.scene.now lines.throws at }
```

The loop invariant (`plain/proofs/Invariants.antt`) has the shape "the pixels made so far are what `each` of the specification allows".

```antt
abbrev pub render {𝓁} : given.render-given {𝓁, _}
render = record {
  loop-at = λ now.
      (now.at ≤ now.at-end) × (now.pixels ∈ each now.at (pixel ε now.scene.now lines.throws));
}
```

It is the same shape as chapter 14's "a claim about the part processed so far".

`fast` uses SIMD, a BVH, threads and inline assembly, but it is proved **against the same `picture`**. The specification doesn't fix how to compute, so every optimization stays within "the freedom the specification left to the implementation".

## 16.5 Doubting the specification itself

A nondeterministic specification widens the implementation's freedom, but there is also the danger that it allows unintended results. So the `theorems` crate proves theorems about the specification.

- With ε = 0, the intersection with a ball matches the textbook solution of the quadratic equation (`BallIsQuadratic`)
- The point hit is unique (`HitIsUnique`)
- No light leaks into a room shut by walls thicker than ε (`ShutRoomIsDark`)

The `equation` crate goes on to prove that the specification converges to the physical equation (`SpecConverges`). Along the way a condition for a scene to be "not degenerate" (`IsOrdinary`) turned out to be needed, and that found a real bug in the demo scene: z-fighting.

## 16.6 The order to read in

1. `README.md` (the big picture)
2. `optics/specs/May.antt` → `Solids.antt` → `Light.antt` → `Picture.antt` (the specification)
3. `plain/src/lib.rt` → `picture.rt` → `light.rt` (the straightforward implementation and its contracts)
4. `plain/proofs/Invariants.antt`, `plain/specs/Refines.antt` (how the implementation matches the specification)
5. `theorems/src/lib.rt` and `theorems/specs/Lib.antt` (checks on the specification)
6. `equation/specs/Equation.antt` → `Limit.antt` (the equation and convergence)

## 16.7 How it maps to chapter 17

| ray_tracer | Chapter 17 (integer square root) |
|---|---|
| `solution` (the equation, the true value) | `RootIsUnique`: only one value meets the specification |
| `picture` (a nondeterministic specification) | `IsRoot n r`: the relation of allowed answers |
| theorems about the specification (`theorems`) | `AlgorithmsAreRoots`, `SpecPinsLinear` |
| `plain` / `fast` (implementations) | `isqrt`: a Rattle implementation that walks the squares by summing odd numbers |
| `claim` (the claim about `main`) | `app`: the exit status is 42 |
