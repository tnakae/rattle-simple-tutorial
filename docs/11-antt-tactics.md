# Chapter 11 Tactics

> 日本語版はこちら → [第 11 章 タクティク](../docs_ja/11-antt-tactics.md)

An AnTT tactic is a **term** placed where a proof belongs. There is no `by`. The code of this chapter is in [`antt/src/Tactics.antt`](../antt/src/Tactics.antt) (checked).

```antt
from Prim.Native.Nat use ℕ, ◌*◌, ◌+◌, ◌-◌, ◌<◌, ◌≤◌
from std.List use List, [], ◌++◌, ◌∷◌
from std.Logic use inl, inr, ◌⊎◌
from std.Path use ◌≡◌
from tutorial.Basics use larger, sum
```

## 11.1 Which one to use

| Goal | Tactic |
|---|---|
| linear equations and inequalities on natural numbers | `omega` |
| a mix of numbers, equations, functions and case splits | `grind` |
| equations about code that branches on `Bool` or `Option` | `grind_qf` |
| the hypotheses contradict each other | `absurd omega` |
| rewriting with equations | `rw L t`, `simp L t` |

Every tactic takes a list such as `(lemma, h x)`. `omega`, `grind` and `grind_qf` also read the hypotheses in the context on their own.

**Before writing a proof by hand, try `omega` first, then `grind`.** Rattle's default tactic is also `grind_qf` and `grind` underneath.

## 11.2 omega: linear arithmetic

```antt
lt-trans : (a b c : ℕ) → a < b → b < c → a + 2 ≤ c
lt-trans a b c p q = omega

monus : (a b : ℕ) → b ≤ a → a - b + b ≡ a
monus a b h = omega
```

`omega` reads `p`, `q` and `h` in the context without being told. Subtraction on natural numbers stops at 0 (`2 - 5 ≡ 0`), so `monus` needs `b ≤ a`.

When it can't prove something, it shows **values that break the goal**.

```antt
bad : (a b : ℕ) → a < b + 1 → a < b
bad a b h = omega
```

```
TacticRefused: in `bad`: `omega`: the goal does not follow from what it read.
All of that holds, and the goal fails, at `a` = 0, `b` = 0. ...
```

And indeed `a = b = 0` is a counterexample. If the values shown are a real counterexample, the claim is wrong; if they are impossible values, you forgot to pass some fact. This way of reading carries straight over to fixing invariants in Rattle.

## 11.3 Passing the induction hypothesis

With `omega`, `sum-append` from chapter 10 gets this short.

```antt
sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
sum-append [] ys = omega
sum-append (x ∷ xs) ys = omega (sum-append xs ys)
```

## 11.4 omega expands products

```antt
square-step : (r : ℕ) → (r + 1) * (r + 1) ≡ r * r + 2 * r + 1
square-step r = omega
```

`omega` expands products, then treats nonlinear terms such as `r * r` as single unknowns. That matters for the integer square root in chapter 17. But it can't do nonlinear reasoning such as `a ≤ b → a * a ≤ b * b` itself, so you make that a lemma and pass it in.

## 11.5 grind and grind_qf

```antt
larger-is-upper : (a b : ℕ) → (a ≤ larger a b) × (b ≤ larger a b)
larger-is-upper a b = grind

larger-comm : (a b : ℕ) → larger a b ≡ larger b a
larger-comm a b = grind_qf
```

`larger` was `cond (ltb x y) y x`. `grind` splits on whether `ltb a b` is `true` or `false`, and combines that with arithmetic. It handles goals with `×` (and) all at once too.

## 11.6 Making and using ⊎

```antt
compare : (a b : ℕ) → (a < b) ⊎ (b ≤ a)
compare a b = omega

use-compare : (a b : ℕ) → (a < b) ⊎ (b ≤ a) → a ≤ larger a b
use-compare a b h = elim h [ inl lt ↦ grind | inr ge ↦ grind ]
```

A value of `⊎` is `inl` (left) or `inr` (right). `elim h [ inl lt ↦ ... | inr ge ↦ ... ]` splits on it, naming the evidence of each case `lt` and `ge`. This way of writing appears just as it is when Rattle proofs go branch by branch through an `if` (chapter 13).

To split on numbers, the standard move is to have `omega` make the split itself.

```antt
let cases : (i < k) ⊎ (k ≤ i) = omega in elim cases [ inl lt ↦ ... | inr ge ↦ ... ]
```

## 11.7 Anything from a contradiction

```antt
impossible : (n : ℕ) → n < n → n ≡ 42
impossible n h = absurd omega
```

`absurd` takes a proof of `⊥` (false) and closes any goal. `omega` can derive `⊥` from contradictory hypotheses.

## Try it

1. Remove the hypothesis `b ≤ a` from `monus`, and read the counterexample `omega` shows.
2. Check whether it still goes through if you change `square-step` to `(r + 2) * (r + 2) ≡ r * r + 4 * r + 4`.
