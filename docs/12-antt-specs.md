# Chapter 12 Writing specifications

> 日本語版はこちら → [第 12 章 仕様を書く](../docs_ja/12-antt-specs.md)

What goes in Rattle's `specs/` is the **definitions** the contracts use. This chapter practises, in AnTT alone, the shapes used when writing specifications. The code is in [`antt/src/Specs.antt`](../antt/src/Specs.antt) (checked).

```antt
from Prim.Native.Nat use ℕ, ◌+◌, ◌≤◌
from native.Bool use ltb
from native.List use get_elem?
from std.Bool use cond
from std.List use List, [], ◌++◌, ◌∷◌, append_assoc
from std.Logic use ◌≢◌, ◌⊎◌
from std.Option use some
from std.Path use refl, ◌≡◌
from tutorial.Basics use larger
```

## 12.1 A predicate is a function that returns a type

```antt
abbrev pub IsEven : ℕ → Type 0
IsEven n = (k : ℕ) × (n ≡ k + k)

six-is-even : IsEven 6
six-is-even = (3, refl)
```

`IsEven n` is the proposition "`n` is even". A function whose type ends in `Type 0` is a predicate. `(k : ℕ) × (n ≡ k + k)` is the existential "there is a `k` with `n ≡ k + k`", and its proof is **a tuple of evidence** (`k`, and a proof of the equation).

`×` is flat: `A × B × C` is a triple. Its components are taken out with `.0`, `.1` and `.2`.

## 12.2 A specification as a function, and as a relation

There are two ways to write a specification.

**As a function**: write a function that computes the answer, and require the implementation's result to equal it.

```antt
abbrev pub larger : ℕ → ℕ → ℕ      -- chapter 9
larger x y = cond (ltb x y) y x
-- contract: ensures { result ≡ specs.larger x y }
```

**As a relation**: write only which answers are allowed.

```antt
abbrev pub IsMax : ℕ → ℕ → ℕ → Type 0
IsMax a b m = (a ≤ m) × (b ≤ m) × ((m ≡ a) ⊎ (m ≡ b))
-- contract: ensures { specs.IsMax x y result }
```

Written as a relation, **how to compute is left to the implementation.** The specification of the ray_tracer in chapter 16 takes this idea all the way (for how intersections are found and how values are rounded, it fixes only the range allowed, not the method of computing).

## 12.3 Proving that an algorithm meets a specification

```antt
larger-is-max : (a b : ℕ) → IsMax a b (larger a b)
larger-is-max a b = grind
```

This is the theorem that `larger`, written as a function (an algorithm), meets `IsMax`, written as a relation (a specification).

## 12.4 A specification that pins down one answer

```antt
max-unique : (a b m n : ℕ) → IsMax a b m → IsMax a b n → m ≡ n
max-unique a b m n p q = grind
```

If a specification written as a relation **determines the answer uniquely**, every implementation that meets it returns the same value. Together with 12.3: "every implementation that meets `IsMax` returns the same value as `larger`". That is the skeleton of chapter 17.

## 12.5 For all, and not

```antt
abbrev pub Absent : ℕ → List ℕ → Type 0
Absent key xs = (i : ℕ) → get_elem? xs i ≢ some key
```

This is the proposition "for every index `i`, item `i` of `xs` is not `key`". `get_elem? xs i` is an index access that returns an `Option`, and Rattle's `xs[i]` takes this form inside contracts.

## 12.6 A recursive specification, and a lemma about it

```antt
abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest

pub below-append : (limit : ℕ) (xs ys : List ℕ) → below limit (xs ++ ys) ≡ below limit xs ++ below limit ys
below-append _ [] _ = refl
below-append limit (x ∷ xs) ys = grind (append_assoc, below-append limit xs ys)
```

`below limit xs` lists, in order, the elements of `xs` below `limit`. To state the result of a `for` loop in Rattle, **a specification that recurses along the structure of the list**, like this one, is the easiest shape to work with (chapter 14).

Tactics don't do induction, so properties of a specification (here, distributing over `++`) are proved by you beforehand, as induction lemmas. In chapter 14 this lemma is added to Rattle's default tactic.

## Rules for writing specifications

- Make definitions in `specs/` `abbrev pub` (contracts can call them by name, and tactics can see through them)
- End the type of a predicate in `Type 0`
- When using a function that returns `bool` as a proposition, add `≡ true`
- A specification that is too weak still lets proofs go through. Check that it covers every case of the result and of the new state

## Try it

1. Remove `((m ≡ a) ⊎ (m ≡ b))` from `IsMax`, and `max-unique` can no longer be proved. Look at the counterexample `grind` shows: it tells you the specification no longer pins down the answer.
2. Try to prove `IsEven 7`, and think about why you can't.
