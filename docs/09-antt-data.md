# Chapter 9 Data types and functions

> 日本語版はこちら → [第 9 章 データ型と関数](../docs_ja/09-antt-data.md)

The code of this chapter is in [`antt/src/Basics.antt`](../antt/src/Basics.antt) and has been checked. Add `pub mod Basics` to `Lib.antt`, then type it in from the top, running `antt check --allow-holes src/Basics.antt` as you go.

## 9.1 Imports

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌
from native.Bool use ltb
from std.Bool use cond
from std.List use List, [], ◌∷◌
from std.Option use Option, none, some
from std.Path use refl, ◌≡◌
```

There are two kinds of natural numbers. **Use the native `ℕ` from `Prim.Native.Nat`.** It computes fast even with large numbers, and it is the only one `omega` and `grind` handle (mixing it with the unary `ℕ` of `std.Nat` is a type error). The native `ℕ` is also what `u32` and the like stand for in Rattle contracts.

Importing a name you don't use gets you a warning.

Here is what each line brings in. **An AnTT file imports nothing automatically**, so you `use` even `ℕ` and `+` yourself (there is nothing like Rust's prelude).

| Imported from | What it brings in |
|---|---|
| `Prim.Native.Nat` | the type of natural numbers `ℕ`, its ways of making them `zero` and `suc`, the operators `◌+◌` `◌*◌` |
| `native.Bool` | `ltb` (less than), `leb` and `eqb`, which compare natural numbers and return a `Bool` |
| `std.Bool` | `Bool`, `true`, `false`, and `cond`, which replaces if |
| `std.List` | the list type `List`, the empty list `[]`, and `◌∷◌`, which puts an element on the front |
| `std.Option` | `Option`, `none`, `some` (the same thing as Rust's `Option`, with lowercase names) |
| `std.Path` | equality `◌≡◌` and its proof `refl` |

Operators are imported under names such as `◌+◌`. `◌` marks where an argument goes, and you use it as `a + b`.

## 9.2 Functions and if

```antt
-- A function is a type signature and clauses
square : ℕ → ℕ
square n = n * n

-- cond instead of if
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

Applying a function needs no parentheses. `larger x y` is the counterpart of Rust's `larger(x, y)` (chapter 7, 7.3). Rust's `if x < y { y } else { x }` is `cond (ltb x y) y x` in AnTT. `cond c a b` is "`a` if `c` is `true`, otherwise `b`", and `ltb x y` returns `x < y` as a truth value (a `Bool`).

> **`x < y` versus `ltb x y`**: in AnTT, `x < y` is a **proposition** (a type, something to prove), and `ltb x y` is a **truth value that can be computed** (a `Bool`). `cond` accepts only a `Bool`, so comparisons inside programs use `ltb`. The same reason is why a Rattle contract that uses a `bool` as a condition writes `b ≡ true`.

`larger` is the same definition as in the Rattle example of chapter 13 (`specs/Lib.antt` in `separate/a`).

## 9.3 Pattern matching and recursion

```antt
pred : ℕ → ℕ
pred zero = zero
pred (suc n) = n

unfoldable pub sum : List ℕ → ℕ
sum [] = 0
sum (x ∷ rest) = x + sum rest
```

Side by side with a Rust `match`:

```rust
fn sum(list: &[u64]) -> u64 {
    match list {
        [] => 0,
        [x, rest @ ..] => x + sum(rest),
    }
}
```

In AnTT you don't write a `match`. You line up **one clause per case**. The `[]` and `(x ∷ rest)` on the left-hand side are patterns, tried from top to bottom.

Follow how `sum [ 1, 2, 3 ]` is computed. `[ 1, 2, 3 ]` is shorthand for `1 ∷ 2 ∷ 3 ∷ []`.

```
sum (1 ∷ 2 ∷ 3 ∷ [])
= 1 + sum (2 ∷ 3 ∷ [])        -- the second clause (x = 1, rest = 2 ∷ 3 ∷ [])
= 1 + (2 + sum (3 ∷ []))
= 1 + (2 + (3 + sum []))
= 1 + (2 + (3 + 0))           -- the first clause
= 6
```

- The natural numbers can also be treated as a type with two shapes: `zero` (0) and `suc n` (the number after `n`, that is `n + 1`). `pred (suc n) = n` says "the number before `n + 1` is `n`". Patterns can't be `0` or `n + 1`; write `zero` and `suc n`.
- A list is `[]` (empty) or `x ∷ rest` (a head and the rest). A literal such as `[ 1, 2, 3 ]` has spaces inside the brackets too.
- Recursion is limited to **structural recursion**: a function may call itself only on a part of its argument (`sum rest`).

## 9.4 Making types with data

```antt
data Shape : Type 0 where
  circle : ℕ → Shape
  rect : ℕ → ℕ → Shape

area3 : Shape → ℕ
area3 (circle r) = 3 * r * r
area3 (rect w h) = w * h
```

This is the same thing as a Rust `enum`.

```rust
enum Shape {
    Circle(u64),
    Rect(u64, u64),
}
```

| Rust | AnTT |
|---|---|
| `enum Shape { ... }` | `data Shape : Type 0 where`, followed by one indented line per shape |
| `Circle(u64)` | `circle : ℕ → Shape` ("takes one `ℕ` and makes a `Shape`") |
| `Rect(u64, u64)` | `rect : ℕ → ℕ → Shape` |
| `Shape::Circle(2)` | `circle 2` |
| `match s { Shape::Circle(r) => ..., ... }` | the clause `area3 (circle r) = ...` |

Each shape (a variant, in Rust) is called a **constructor**, and its type is written as "argument types → the type it makes".

`Type 0` is the collection of ordinary types (chapter 7, 7.8; Lean's `Type`, Agda's `Set`). Propositions are types too, so the type of a proposition is usually `Type 0` as well.

Types can take type arguments too. `{ℓ}` is a universe-level argument, written right after the name.

```antt
pub data Tree {ℓ} (A : Type ℓ) : Type ℓ where
  leaf : Tree A
  node : Tree A → A → Tree A → Tree A

unfoldable pub size {ℓ} : {A : Type ℓ} → Tree A → ℕ
size leaf = 0
size (node l x r) = suc (size l + size r)

unfoldable pub mirror {ℓ} : {A : Type ℓ} → Tree A → Tree A
mirror leaf = leaf
mirror (node l x r) = node (mirror r) x (mirror l)
```

`{A : Type ℓ}` is an implicit argument, inferred without the caller writing it.

## 9.5 Exporting and unfolding: `pub`, `unfoldable pub`, `abbrev pub`

Using a name from another module needs `pub`. Beyond that, you choose **whether to show its insides as well**.

| Written | Other modules can use the name | Other modules can unfold it |
|---|---|---|
| (nothing) | no | no |
| `pub f` | yes | no (it is handled only through lemmas) |
| `unfoldable pub f` | yes | only where `unfolding f` is written |
| `abbrev pub f` | yes | always (it unfolds automatically) |

Chapter 10 proves things about `sum` and `mirror` from another module, so they are `unfoldable pub` here. **Definitions in Rattle's `specs/` are, as a rule, `abbrev pub`**: contracts can refer to them by name, and tactics can see through them (chapter 13).

## 9.6 Option and elim

```antt
head : List ℕ → Option ℕ
head [] = none
head (x ∷ _) = some x

or_zero : Option ℕ → ℕ
or_zero o = elim o [ none ↦ 0 | some v ↦ v ]
```

`elim e [ p ↦ a | q ↦ b ]` is an expression, the counterpart of Rust's `match`.

## 9.7 record

```antt
record Point : Type 0 where
  x : ℕ
  y : ℕ

origin : Point
origin = record { x = 0; y = 0 }

shift : Point → Point
shift p = record p { x = p.x + 1 }
```

`record p { x = ... }` is Rust's `Point { x: ..., ..p }`. As you will see, Rattle proofs are written by filling in a record whose fields are the goals.

## 9.8 Checking by computation

```antt
check-square : square 7 ≡ 49
unfolding square
check-square = refl

check-sum : sum [ 1, 2, 3, 4 ] ≡ 10
unfolding sum
check-sum = refl

check-larger : larger 3 8 ≡ 8
check-larger = refl
```

`larger` is an `abbrev`, so it needs no `unfolding` line.

## Try it

1. See what happens when you delete `unfolding sum` from `check-sum`.
2. Add `triangle : ℕ → ℕ → Shape` to `Shape`, and `area3` is rejected with `MissingCases`. Paste in the clause the error shows to fix it.
3. To compute something with `antt nf src/Basics.antt`, add `total : ℕ` and `total = sum [ 5, 6, 7 ]` and run it.
