# Chapter 10 Equality and induction

> 日本語版はこちら → [第 10 章 等式と帰納法](../docs_ja/10-antt-proofs.md)

The code of this chapter is in [`antt/src/Proofs.antt`](../antt/src/Proofs.antt) (checked). It imports definitions from `Basics`, in chapter 9.

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from native.Nat use add_assoc, zero-add
from std.List use List, [], ◌++◌, ◌∷◌
from std.Path use ap, refl, sym, ◌∙◌, ◌≡◌
from tutorial.Basics use Tree, leaf, mirror, node, size, sum
```

Another module of the same library is written starting from the library's name, as `tutorial.Basics`.

## 10.1 A proposition is a type, and a proof is a value

```antt
two-plus-two : 2 + 2 ≡ 4
two-plus-two = refl
```

`a ≡ b` is the proposition (type) "`a` and `b` are equal". `refl` is its proof when both sides compute to the same thing.

A universal proposition, "for every `n`, …", is written as the function type `(n : ℕ) → ...`. A proof of it is a function that takes `n` and returns a proof.

| Logic | AnTT |
|---|---|
| ∀ x. P x | `(x : A) → P x` |
| P implies Q | `P → Q` |
| P and Q | `P × Q` |
| P or Q | `P ⊎ Q` |
| ∃ x. P x | `(x : A) × P x` |
| false | `⊥` |
| not P | `¬ P` (`P → ⊥`) |
| a ≠ b | `a ≢ b` |

## 10.2 Tools for equations: sym, ∙ and ap

```antt
flip {ℓ} : {A : Type ℓ} {a b : A} → a ≡ b → b ≡ a
flip p = sym p

chain {ℓ} : {A : Type ℓ} {a b c : A} → a ≡ b → b ≡ c → a ≡ c
chain p q = p ∙ q

through : (f : ℕ → ℕ) (a b : ℕ) → a ≡ b → f a ≡ f b
through f a b p = ap f p
```

| Tool | Meaning | Name in Lean |
|---|---|---|
| `sym p` | turns it around | `symm` |
| `p ∙ q` | chains two (transitivity) | `trans` |
| `ap f p` | applies `f` to both sides | `congrArg` |

## 10.3 Induction is a recursive function: building a proof step by step

AnTT has no `induction` tactic. **A proof by induction is written as a recursive function that splits into clauses.** The recursive call is the induction hypothesis.

Here you build `sum-append` ("the total of two joined lists is the sum of their totals"), whose holes you opened in chapter 8, **one step at a time, in conversation with the checker**. Each step shows the output that really appears. Type the same steps in yourself and compare the outputs.

The file starts like this (make it as `src/Walk.antt`, and add `pub mod Walk` to `Lib.antt`).

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from native.Nat use add_assoc, zero-add
from std.List use List, [], ◌++◌, ◌∷◌
from std.Path use ap, sym, ◌∙◌, ◌≡◌
from tutorial.Basics use sum

sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
```

### Step 1: make the whole thing a hole

```antt
sum-append xs ys = ?whole
```

```
$ antt check --allow-holes src/Walk.antt
src/Walk.antt:9:20: goal ?whole in `sum-append`
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ sum (xs ++ ys) ≡ sum xs + sum ys  (`xs ++ ys` computes no further: `◌++◌` matches on `xs`; `sum xs` computes no further: `sum` matches on `xs`)
```

How to read it:

- Above `⊢` is **what you can use** (the context): two lists, `xs` and `ys`.
- Right of `⊢` is **what you must prove** (the goal).
- The hints in parentheses matter. "`xs ++ ys` computes no further, because `++` matches on `xs`", and "`sum xs` computes no further either, because `sum` matches on `xs`". In other words, it is telling you that **splitting on `xs` lets the computation go on**.

### Step 2: split on `xs`

Following the hint, split into the case where `xs` is empty, `[]`, and the case `x ∷ xs` (a head `x` and the rest `xs`). Write two clauses, both holes.

```antt
sum-append [] ys = ?base
sum-append (x ∷ xs) ys = ?step
```

```
src/Walk.antt:9:20: goal ?base in `sum-append`
    ys : List ℕ
    unfolding sum
  ⊢ sum ([] ++ ys) ≡ sum [] + sum ys  (computed: sum ys ≡ 0 + sum ys)  ...
src/Walk.antt:10:26: goal ?step in `sum-append`
    x : ℕ
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ sum (x ∷ xs ++ ys) ≡ sum (x ∷ xs) + sum ys  (computed: x + sum (xs ++ ys) ≡ x + sum xs + sum ys)  ...
```

`(computed: ...)` is the goal after the definitions have been computed.

- `?base` became `sum ys ≡ 0 + sum ys`.
- `?step` became `x + sum (xs ++ ys) ≡ x + sum xs + sum ys`. It contains `sum (xs ++ ys)`, which is exactly the left-hand side of the **induction hypothesis** `sum-append xs ys : sum (xs ++ ys) ≡ sum xs + sum ys`.

### Step 3: fill in the empty case

`sum ys ≡ 0 + sum ys` is "`0 + n ≡ n`" with its sides swapped. Look for the lemma in the library (`antt type`, from chapter 8, 8.3).

```
$ antt type src/Proofs.antt native.Nat.zero-add
(n : ℕ) → Prim.Native.Nat.zero + n ≡ n
```

`zero-add (sum ys)` proves `0 + sum ys ≡ sum ys`, so `sym` turns it around.

```antt
sum-append [] ys = sym (zero-add (sum ys))
```

### Step 4: use the induction hypothesis

The goal of `?step` was `x + sum (xs ++ ys) ≡ x + sum xs + sum ys`. Adding `x +` to both sides of the induction hypothesis `sum-append xs ys` (`ap (λ s. x + s)`, the `ap` of 10.2) gives `x + sum (xs ++ ys) ≡ x + (sum xs + sum ys)`. Its left-hand side now matches the goal's, so make the right of `∙` (chaining) a hole and look at what is left.

```antt
sum-append (x ∷ xs) ys = ap (λ s. x + s) (sum-append xs ys) ∙ ?rest
```

```
src/Walk.antt:10:63: goal ?rest in `sum-append`
    x : ℕ
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ x + (sum xs + sum ys) ≡ sum (x ∷ xs) + sum ys  (computed: x + (sum xs + sum ys) ≡ x + sum xs + sum ys)  ...
```

What is left is `x + (sum xs + sum ys) ≡ x + sum xs + sum ys`, which is just the **associativity** of addition (`x + sum xs + sum ys` reads as `(x + sum xs) + sum ys`).

### Step 5: close it with associativity

```
$ antt type src/Proofs.antt native.Nat.add_assoc
(n : ℕ) → (m : ℕ) → (k : ℕ) → n + m + k ≡ n + (m + k)
```

It goes the other way, so add `sym`.

```antt
sum-append [] ys = sym (zero-add (sum ys))
sum-append (x ∷ xs) ys = ap (λ s. x + s) (sum-append xs ys) ∙ sym (add_assoc x (sum xs) (sum ys))
```

```
src/Walk.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes
```

Done. It is the same as `sum-append` in `antt/src/Proofs.antt`. When you have finished checking, delete `Walk.antt` and the `pub mod Walk` in `Lib.antt`.

### Summary: how to build a proof

1. Make the whole thing `?`, and read the goal and the hints
2. Split on the variable the hint points to (add clauses)
3. Read the `(computed: ...)` of each case
4. Apply the induction hypothesis (your own recursive call) or a lemma, make what is left `?`, and read again
5. Repeat until there are no holes

With the tactics of chapter 11, steps 3 to 5 come down to `omega (sum-append xs ys)`. Even so, the routine of **read the goal → take one step → read again** is exactly the same in Rattle proofs.

## 10.4 rw: rewrite, then close

```antt
mirror-mirror {ℓ} : {A : Type ℓ} (t : Tree A) → mirror (mirror t) ≡ t
unfolding mirror
mirror-mirror leaf = refl
mirror-mirror (node l x r) = rw (mirror-mirror l, mirror-mirror r) refl
```

`rw (e1, e2) t` rewrites the goal with the equations `e1` and `e2`, from left-hand side to right-hand side, and proves what is left with `t`. Here, rewriting with the two induction hypotheses makes the goal `node l x r ≡ node l x r`, which `refl` closes.

## 10.5 Passing induction hypotheses to a tactic

```antt
size-mirror {ℓ} : {A : Type ℓ} (t : Tree A) → size (mirror t) ≡ size t
unfolding size mirror
size-mirror leaf = refl
size-mirror (node l x r) = omega (size-mirror l, size-mirror r)
```

The goal is `suc (size (mirror r) + size (mirror l)) ≡ suc (size l + size r)`. Pass the two hypotheses to `omega`, and it settles it, commutativity of addition included. Tactics don't do induction for you, so **passing the recursive calls yourself as facts** is the standard pattern.

## Try it

1. In the second clause of `sum-append`, what happens if you write `sum-append (x ∷ xs) ys` instead of `sum-append xs ys`? (It should be `NotStructural`.)
2. Change `rw (mirror-mirror l, mirror-mirror r) refl` to `rw (mirror-mirror l) ?rest`, and read the goal that is left.
