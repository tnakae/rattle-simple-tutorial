# Chapter 17 Building three small layers: the integer square root

> 日本語版はこちら → [第 17 章 小さな三層構造を作る：整数平方根](../docs_ja/17-roots.md)

This chapter reproduces the structure of ray_tracer from chapter 16 with the integer square root (the `r` with `r * r ≤ n < (r + 1) * (r + 1)` for a given `n`). The finished version is in [`crates/`](../crates).

```
crates/                           a Bazel module (the shape from chapter 1, 1.4)
├── MODULE.bazel, .bazelrc, .bazelversion
├── roots/    specification, algorithms, theorems   (ray_tracer's optics + equation + theorems)
│   ├── specs/Lib.antt
│   ├── src/lib.rt                  hold(), with the theorems listed in its ensures
│   └── proofs/Lib.antt
├── isqrt/    the Rattle implementation              (ray_tracer's plain)
│   ├── src/lib.rt
│   └── proofs/Invariants.antt, Lib.antt
└── app/      the claim about the whole program      (ray_tracer's claim)
    ├── src/main.rt
    └── proofs/Lib.antt
```

This is how the proofs connect.

```
  algorithms linear / bisect (AnTT functions)
        │  linear-correct, bisect-correct
        ▼
  spec IsRoot n r ──── root-unique: only one r meets the spec
        ▲
        │  the ensures of isqrt (proved with a loop invariant)
  impl isqrt (Rattle)
        │
        ▼  from root-unique
  claim: main returns 42
```

> **What has been checked**: `roots/specs/Lib.antt` has been confirmed to be accepted by the AnTT checker (`antt check specs`). The `.rt` files and `proofs/` can be checked only by the Rattle compiler on x86-64 Linux, so they are **unverified**. They follow the same style as the verified examples in the Rattle repository, but check them with the steps in 17.6, and fill in any goals left by looking at the output of `.dev`.

## 17.1 The specification layer: `IsRoot` and uniqueness

First, write **what should be computed** as a relation (chapter 12, 12.2).

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌, ◌-◌, ◌/◌, ◌<◌, ◌≤◌
from native.Bool use leb, ltb
from std.Bool use cond
from std.Logic use inl, inr, ◌⊎◌
from std.Path use refl, subst, ◌≡◌

-- ---- Specification: r is the integer square root of n
abbrev pub IsRoot : ℕ → ℕ → Type 0
IsRoot n r = (r * r ≤ n) × (n < (r + 1) * (r + 1))
```

Next, prove that this specification **pins down a single answer**. This is the theorem that corresponds to "from the specification to the true value" in ray_tracer.

```antt
-- Lemma: squaring is monotone (omega does no nonlinear reasoning, so the difference d is made a variable and expanded)
sq-mono-by : (a b d : ℕ) → b ≡ a + d → a * a ≤ b * b
sq-mono-by a b d e = rw e omega

pub sq-mono : (a b : ℕ) → a ≤ b → a * a ≤ b * b
sq-mono a b h = sq-mono-by a b (b - a) omega

pub root-unique : (n a b : ℕ) → IsRoot n a → IsRoot n b → a ≡ b
root-unique n a b p q =
    let ab = sq-mono (a + 1) b in
    let ba = sq-mono (b + 1) a in
    let cases : (a + 1 ≤ b) ⊎ (b + 1 ≤ a) ⊎ (a ≡ b) = omega in
    elim cases [
      | inl lt ↦ absurd (omega (ab lt))
      | inr rest ↦ elim rest [ inl gt ↦ absurd (omega (ba gt)) | inr same ↦ same ]
    ]
```

The idea of the proofs:

- `sq-mono-by`: rewriting `b` with `b ≡ a + d` makes the goal `a * a ≤ (a + d) * (a + d)`. `omega` expands products (chapter 11, 11.4) and treats the nonlinear terms of `a * a + 2 * a * d + d * d` as nonnegative unknowns, so that closes it.
- `root-unique`: if `a < b`, then `(a + 1)² ≤ b² ≤ n < (a + 1)²`, a contradiction; `b < a` likewise; what is left is `a ≡ b`. `omega` is made to produce the three-way split itself (chapter 11, 11.6), and the contradictory cases are closed with `absurd`.

## 17.2 The algorithm layer: two reference algorithms

Write two algorithms that can be run, as AnTT functions. Recursion has to be structural, so they take **fuel** (`fuel`, a limit on the number of steps) as an argument.

```antt
-- Algorithm 1: count r up one at a time (fuel makes it structural recursion)
abbrev pub climb : (fuel n r : ℕ) → ℕ
climb zero n r = r
climb (suc fuel) n r = cond (leb ((r + 1) * (r + 1)) n) (climb fuel n (r + 1)) r

abbrev pub linear : ℕ → ℕ
linear n = climb (suc n) n 0
```

The proof of correctness takes the form of **a generalized lemma whose hypotheses are the loop invariant**, shown by induction. `r * r ≤ n` is the invariant, and `n < r + fuel` says "there is enough fuel".

```antt
pub climb-correct : (fuel n r : ℕ) → r * r ≤ n → n < r + fuel → IsRoot n (climb fuel n r)
climb-correct zero n r low within = (low, omega)
climb-correct (suc fuel) n r low within =
    let cases : ((r + 1) * (r + 1) ≤ n) ⊎ (n < (r + 1) * (r + 1)) = omega in
    elim cases [
      | inl up ↦ let ih = climb-correct fuel n (r + 1) up omega in grind
      | inr stop ↦ grind
    ]

pub linear-correct : (n : ℕ) → IsRoot n (linear n)
linear-correct n = climb-correct (suc n) n 0 omega omega
```

- When the fuel runs out: `n < r`. Expanding `(r + 1)²` gives `r * r + 2r + 1 > n`, so `omega` closes it.
- When the next square is at most `n`: recurse with `r + 1` (`ih` is the induction hypothesis). `grind` uses `leb (...) n ≡ true` to open the `cond`, and combines it with `ih`.
- Otherwise: `r` itself is the answer.

The second is bisection. It halves the interval while keeping `lo * lo ≤ n < hi * hi`.

```antt
abbrev pub search : (fuel n lo hi : ℕ) → ℕ
search zero n lo hi = lo
search (suc fuel) n lo hi =
    let mid = (lo + hi) / 2 in
    cond (ltb (lo + 1) hi) (cond (leb (mid * mid) n) (search fuel n mid hi) (search fuel n lo mid)) lo

abbrev pub bisect : ℕ → ℕ
bisect n = search (suc n) n 0 (suc n)

pub search-correct : (fuel n lo hi : ℕ)
    → lo * lo ≤ n → n < hi * hi → lo < hi → hi ≤ lo + fuel + 1
    → IsRoot n (search fuel n lo hi)
search-correct zero n lo hi low high order width = let one : hi ≡ lo + 1 = omega in (low, subst (λ h. n < h * h) one high)
search-correct (suc fuel) n lo hi low high order width =
    let mid = (lo + hi) / 2 in
    let wide : (lo + 1 < hi) ⊎ (hi ≡ lo + 1) = omega in
    elim wide [
      | inr one ↦ grind
      | inl more ↦
          let cases : (mid * mid ≤ n) ⊎ (n < mid * mid) = omega in
          elim cases [
            | inl up ↦ let ih = search-correct fuel n mid hi up high omega omega in grind
            | inr down ↦ let ih = search-correct fuel n lo mid low down omega omega in grind
          ]
    ]

pub bisect-correct : (n : ℕ) → IsRoot n (bisect n)
bisect-correct n = search-correct (suc n) n 0 (suc n) omega omega omega omega
```

When the fuel runs out, `hi ≡ lo + 1`, so `subst` moves `n < hi * hi` over to `n < (lo + 1) * (lo + 1)` (using `rw` here gets you told that it found no place to rewrite; read the wording of that error). `omega` handles division by a constant, as in `(lo + hi) / 2`, so `omega` shows `lo < mid < hi`.

## 17.3 Combining the theorems

From uniqueness and the two correctness proofs, **the two algorithms return the same value** follows without comparing computations.

```antt
pub algorithms-agree : (n : ℕ) → linear n ≡ bisect n
algorithms-agree n = root-unique n (linear n) (bisect n) (linear-correct n) (bisect-correct n)

pub root-1764 : (r : ℕ) → IsRoot 1764 r → r ≡ 42
root-1764 r p = root-unique 1764 r 42 p (omega, omega)

linear-1764 : linear 1764 ≡ 42
linear-1764 = refl

bisect-1764 : bisect 1764 ≡ 42
bisect-1764 = refl
```

`linear-1764` and `bisect-1764` are values checked by computation (`antt nf` computes them too). `root-1764` is a claim that doesn't rely on computation: 42 is the only thing that meets the specification.

Finally, give the theorems names as types, so that Rattle contracts can refer to them.

```antt
abbrev pub RootIsUnique : Type 0
RootIsUnique = (n a b : ℕ) → IsRoot n a → IsRoot n b → a ≡ b

abbrev pub AlgorithmsAreRoots : Type 0
AlgorithmsAreRoots = ((n : ℕ) → IsRoot n (linear n)) × ((n : ℕ) → IsRoot n (bisect n))

abbrev pub SpecPinsLinear : Type 0
SpecPinsLinear = (n r : ℕ) → IsRoot n r → r ≡ linear n

pub spec-pins-linear : SpecPinsLinear
spec-pins-linear n r p = root-unique n r (linear n) p (linear-correct n)
```

`SpecPinsLinear` is the theorem "**every implementation that meets the specification returns the same value as the reference algorithm `linear`**". The implementation in 17.4 is proved only against the specification, and this theorem makes it agree with the algorithm automatically.

### Checking with AnTT alone

This file imports only `std` and `native`, so it can be checked without Rattle. `roots/antt-project.json` points `src` at `specs`.

```sh
cd crates/roots
antt check specs       # 20 declaration(s) admitted, 0 not
```

### The rest of the roots crate

`roots/src/lib.rt`: as with `theorems` in ray_tracer, the theorems are listed in the `ensures` of a function that does nothing.

```rattle
#![total]

pub fn hold()
    ensures { specs.RootIsUnique × specs.AlgorithmsAreRoots × specs.SpecPinsLinear }
{}
```

`roots/proofs/Lib.antt`: answers the goal `hold-returns` with a tuple of the proofs of the theorems.

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.roots.crate.needs
from Rattle.roots.specs use bisect-correct, linear-correct, root-unique, spec-pins-linear

pub hold-returns {𝓁} : needs.hold-returns-goal {𝓁}
hold-returns _ = (root-unique, (linear-correct, bisect-correct), spec-pins-linear)
```

`roots/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "roots",
    deps = ["@rattle//library/std"],
)
```

## 17.4 The implementation layer: `isqrt`

The implementation doesn't copy the AnTT algorithm as it is. It picks a method that **doesn't multiply**. Since `1 + 3 + 5 + ... + (2r - 1) = r²`, adding the odd numbers walks through the squares in order. That way linear arithmetic alone settles the proof obligations of the operations.

`isqrt/src/lib.rt`:

```rattle
#![total]

ghost { from Rattle.roots.specs use IsRoot };

pub fn isqrt(n: u32) -> u32
    ensures { IsRoot n result }
{
    let wide = n as u64;
    let mut square: u64 = 0; // always r * r
    let mut odd: u64 = 1; // always 2 * r + 1
    let mut r: u64 = 0;
    while square + odd <= wide {
        square += odd;
        odd += 2;
        r += 1;
    }
    r as u32
}
```

- `ghost { from Rattle.roots.specs use IsRoot };` brings the specification of another crate into the contract (just as `plain` in ray_tracer brings in `picture` from `optics`).
- The contract is **only the specification `IsRoot`**. Agreement with the algorithm follows from `SpecPinsLinear`, so it isn't written here.

`isqrt/proofs/Invariants.antt`: the loop is called `loop-square`, after `square`, the first variable its condition reads.

```antt
from RattleGenerated.Prelude use ThisTarget
mod invariants ⦃this_target : ThisTarget⦄ where

from Prim.Native.Nat use ◌*◌, ◌+◌, ◌-◌, ◌≤◌
from Rattle.isqrt.crate.given use isqrt-given
from std.Path use ◌≡◌

abbrev pub isqrt {𝓁} : isqrt-given {𝓁, _}
isqrt = record {
  loop-square = λ now.
      (now.square ≡ now.r * now.r)
      × (now.odd ≡ 2 * now.r + 1)
      × (now.square ≤ now.wide)
      × (now.r ≤ now.square)
      × (now.wide ≡ now.n);
  loop-square-measure = λ now. now.wide - now.square;
}
```

Check what each term is for. **The invariant is chosen so that it is preserved using only linear facts (treating `r * r` as one unknown).**

| Term | Role |
|---|---|
| `square ≡ r * r` | the first half of `IsRoot` on leaving. Preserved by `r*r + 2r + 1 ≡ (r+1)*(r+1)` (which `omega` expands) |
| `odd ≡ 2 * r + 1` | gives `n < (r+1)*(r+1)` on leaving |
| `square ≤ wide` | preserved by the loop's condition |
| `r ≤ square` | `r + 1 ≤ square + odd` is preserved linearly. Used to show `odd ≤ 2n + 1` and that `r as u32` fits |
| `wide ≡ n` | connects `wide` to the argument `n` |
| the measure `wide - square` | goes down every time, since `odd ≥ 1` |

For overflow: from `square ≤ wide < 2³²` and `odd = 2r + 1 ≤ 2·square + 1 < 2³³`, `square + odd`, `odd + 2` and `r + 1` all fit in a `u64`.

`isqrt/proofs/Lib.antt`: the other goals are left to the default tactic.

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

`isqrt/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "isqrt",
    deps = [
        "//roots",
        "@rattle//library/std",
    ],
)
```

## 17.5 The claim layer: `app`

Last, write the claim about the whole program. `main` promises "the exit status is 42".

`app/src/main.rt`:

```rattle
#[total]
fn main() -> u8
    ensures { result ≡ 42 }
{
    let r = isqrt::isqrt(1764);
    prove! { r ≡ 42 };
    r as u8
}
```

`prove!` claims one fact partway through the body, and makes the goal `prove`. The goals after it (that `r as u8` fits, and the `ensures`) can use it as `known.prove`.

`app/proofs/Lib.antt`:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.app.crate.needs use main-prove-goal
from Rattle.roots.specs use root-1764

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic

pub main-prove {𝓁} : main-prove-goal {𝓁}
main-prove known = root-1764 _ known.isqrt-r.ensures.value
```

`known.isqrt-r` is the step "called `isqrt` and received the result in `r`", and `.ensures.value` is its (first, unnamed) `ensures` clause, that is, `IsRoot 1764 r`. Passing that to `root-1764` gives `r ≡ 42`. Notice that **the claim is proved without touching the body of `isqrt` at all, only from its contract (the specification) and a theorem about the specification**. Swap `isqrt` for bisection, and as long as the contract stays the same, this proof still goes through.

`app/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "//isqrt",
        "//roots",
        "@rattle//library/std",
    ],
)
```

## 17.6 Building and checking (x86-64 Linux)

The `path` in `MODULE.bazel` points at the `rattle/` folder of the Rattle repository placed next to this one (`../../rattle/rattle`). If yours is elsewhere, change the paths in `crates/MODULE.bazel` and `crates/.bazelrc`.

```sh
cd crates
bazel run //roots:roots.dev
bazel run //isqrt:isqrt.dev
bazel run //app:app.dev
bazel build //roots //isqrt //app   # verified if every one exits with 0
bazel run //app; echo $?            # 42
```

What to do when goals are left (a recap of chapters 13 and 14):

1. In the output of `.dev`, read the name of each goal left and the facts you can use (`known.…`). Copy names; don't guess them
2. Think about whether the goal really follows from the facts shown. If it doesn't, the invariant is too weak. Read the counterexample from `omega` / `grind`
3. If it does, answer that one goal with `pub isqrt-GoalName {𝓁} : isqrt-GoalName-goal {𝓁}`, or add a lemma to `default_tactic`. For example, if the expansion of `(r + 1) * (r + 1)` gets stuck, add `square-step` from chapter 11 as a lemma
4. Finally, break the body on purpose (change `odd += 2` to `odd += 1`, say) and check that the build fails

## 17.7 Further exercises

1. **An implementation by bisection**: rewrite `isqrt` with bisection, and prove it with the same `ensures { IsRoot n result }`. For the invariant, the hypotheses of `search-correct` (`lo * lo ≤ n`, `n < hi * hi`, `lo < hi`) work as they are. Proving that `mid * mid` doesn't overflow needs nonlinear reasoning, so add `sq-mono` (from `mid ≤ 65536` to `mid * mid ≤ 65536 * 65536`) to `default_tactic`, or answer that goal by hand. The proof of `app` should go through unchanged.
2. **Agreement with the algorithm as a contract**: add `ensures agrees { result ≡ linear n }` to `isqrt` and prove it. For the goal `returns-clause-agrees`, build `IsRoot` from the facts on leaving the loop, and apply `spec-pins-linear`.
3. **Doubting the specification**: what happens if you delete the second half of `IsRoot`, `n < (r + 1) * (r + 1)`? An `isqrt` that always returns 0 then gets through, and `root-unique` can no longer be proved. See for yourself how the theorems about the specification (`hold` in `roots`) catch a specification that is too weak.

## Summary

| Layer | In this tutorial | The theorems that bind it |
|---|---|---|
| specification | `IsRoot` (a relation) | `root-unique`: there is only one answer |
| algorithms | `linear`, `bisect` (AnTT functions) | `linear-correct`, `bisect-correct`, `algorithms-agree` |
| implementation | `isqrt` (Rattle) | `ensures { IsRoot n result }` (proved with an invariant) |
| claim | `main` returns 42 | `root-1764` (from the specification alone) |

With this structure, making the implementation faster leaves the specification layer and the claim layer unchanged. This reproduces, on a small scale, what ray_tracer does by proving `plain` and `fast` against the same `picture`.
