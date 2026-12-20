# Chapter 9 Data types and functions

> 日本語版はこちら → [第 9 章 データ型と関数](../docs_ja/09-antt-data.md)

The code of this chapter is in [`antt/src/Basics.antt`](../antt/src/Basics.antt) and has been checked. Add `pub mod Basics` to `Lib.antt`, then type it in from the top, running `antt check --allow-holes src/Basics.antt` as you go.

In this chapter you learn:

- how to write a function (a type signature and clauses), and `cond`, which replaces `if`
- the marks `unfoldable` and `abbrev`, which decide **whether a definition's insides are shown**
- pattern matching and recursion
- making your own types with `data` (Rust's `enum`) and `record` (Rust's `struct`)
- checking that a definition computes the right value, with `refl` and `antt nf`

## 9.1 Imports

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌
from native.Bool use ltb
from std.Bool use cond
from std.List use List, [], ◌∷◌
from std.Option use Option, none, some
from std.Path use refl, ◌≡◌
```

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

There are two kinds of natural numbers. **Use the native `ℕ` from `Prim.Native.Nat`.** It computes fast even with large numbers, and it is the only one `omega` and `grind` handle (mixing it with the unary `ℕ` of `std.Nat` is a type error). The native `ℕ` is also what `u32` and the like stand for in Rattle contracts.

Importing a name you don't use gets you a warning. Forgetting an import gets you an error whose first sentence says where to import it from (chapter 8, 8.4).

## 9.2 Functions and if

```antt
-- A function is a type signature and clauses
square : ℕ → ℕ
square n = n * n

-- cond instead of if
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

A function has two parts (chapter 7, 7.2).

- The **type signature** `square : ℕ → ℕ`: "`square` takes an `ℕ` and returns an `ℕ`". With two arguments you stack the arrows, as in `ℕ → ℕ → ℕ`; the last type is the return type.
- The **clauses** `square n = n * n`: the left side names the arguments, and the right side is the result. It is Rust's `fn square(n: u64) -> u64 { n * n }`. There is no `return` and no `;`.

Applying a function needs no parentheses. `larger x y` is the counterpart of Rust's `larger(x, y)` (chapter 7, 7.3).

Rust's `if x < y { y } else { x }` is `cond (ltb x y) y x` in AnTT.

- `ltb x y` returns `x < y` as a truth value (a `Bool`).
- `cond c a b` is "`a` if `c` is `true`, otherwise `b`". `cond` is no special syntax either: it is an ordinary function of three arguments.

> **`x < y` versus `ltb x y`**: in AnTT, `x < y` is a **proposition** (a type, something to prove), and `ltb x y` is a **truth value that can be computed** (a `Bool`). `cond` accepts only a `Bool`, so comparisons inside programs use `ltb`. The same reason is why a Rattle contract that uses a `bool` as a condition writes `b ≡ true`.

The `abbrev pub` in front of `larger`'s signature is a mark that decides **how this definition is shown to other modules**. Section 9.3 explains it. `larger` is the same definition as in the Rattle example of chapter 13 (`specs/Lib.antt` in `separate/a`).

## 9.3 Can the insides be seen: `pub`, `unfolding`, `unfoldable`, `abbrev`

This is where people who start writing AnTT stumble most. The section is a little long, but once you have it, the errors in later chapters become much easier to read.

### A definition has a name and insides

The definition `square` holds two things.

- **The name and the type**: "there is a function `square` of type `ℕ → ℕ`"
- **The insides** (the clauses): "`square n` is `n * n`"

In Rust you can always run a function's body. AnTT is different: **by default, nobody can see a definition's insides, not even the rest of its own file.** To the checker, a definition whose insides it cannot see is a closed box. `square 7` stays `square 7` and never computes to `49`.

That is why you wrote `unfolding double` in chapter 8. Let's see it again. Delete the line `unfolding sum` from `check-sum` at the end of this chapter (9.8) and check, and it is rejected like this:

```
src/Basics.antt:74:13: TypeMismatch: in `check-sum`: write the line `unfolding sum` under the signature, as its one such line: a trial run with it got past this refusal
  `sum` does not unfold here: ...
  expected type `sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ []) ≡ 10`, but this has type `sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ []) ≡ sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ [])`
```

`sum [ 1, 2, 3, 4 ]` does not compute, so the checker cannot tell that it equals `10`.

To **unfold** a definition is to replace its name with its insides and go on computing. Unfolding `square 7` gives `7 * 7`, and computing further gives `49`.

### Why hidden by default

It looks inconvenient, but there are reasons.

1. **Changing the insides breaks fewer users.** If users rely only on properties proved about `sum` (lemmas), you can change how `sum` is written and fix just the lemmas. It is the same idea as keeping a Rust struct's fields private and showing only its methods.
2. **Checking is faster.** When you change the insides, only the declarations that unfold them are checked again. And comparing two expressions does not unfold hidden definitions without end.
3. **You can see what a proof relies on.** The line `unfolding sum` above a proof tells you that the proof depends on exactly how `sum` is written.

### Four ways to write it

How much is shown is a combination of "can the name be used" (`pub`) and "can the insides be seen".

| Written | Other modules can use the name | See the insides in its own module (and those below it) | See the insides in other modules |
|---|---|---|---|
| `f` (no mark) | no | only where `unfolding f` is written | — |
| `pub f` | yes | only where `unfolding f` is written | never (it is handled only through lemmas) |
| `unfoldable pub f` | yes | only where `unfolding f` is written | only where `unfolding f` is written |
| `abbrev pub f` | yes | always (it unfolds automatically) | always (it unfolds automatically) |

- **`pub`**: the same as Rust's `pub`. Other modules can use the name. It does not show the insides.
- **`unfolding f`**: a line written right under a signature. It means "inside this declaration, `f` may be unfolded". You can list several, as in `unfolding sum mirror`. It applies to that declaration only.
- **`unfoldable`**: a mark that widens where the line `unfolding f` may be written. Without it, only the module that declares `f` and the modules below it may write `unfolding f`. With it, anywhere that can name `f` may. So it goes together with `pub`, as `unfoldable pub`.
- **`abbrev`** (abbreviation): makes a definition that **always unfolds, everywhere**, with no `unfolding` line. The name is only a short name for a longer expression. It is Lean's `@[reducible] def`.

Putting an `abbrev` definition on an `unfolding` line does nothing, and the checker notes that the name can go:

```
note: `larger` is an `abbrev` with no `unfolding` line of its own, so it unfolds everywhere already: on this `unfolding` line the name does nothing and can go (in `check-larger`)
```

### Try it: what happens when you change a mark

The definitions of this chapter are used by `Proofs.antt`, `Tactics.antt` and `Specs.antt` of chapters 10 to 12. Change a mark and run `antt check src` to see the difference (put it back afterwards).

**Change `unfoldable pub sum` to `pub sum`.** `Proofs.antt` of chapter 10 writes `unfolding sum` to prove properties of `sum`. Once `sum` is no longer `unfoldable`, other modules cannot unfold it.

```
src/Proofs.antt:24:11: Scope: in `sum-append`: `sum` cannot be unfolded here: take it out of this `unfolding` and use a lemma about it; or, if you can change where it is declared, mark it `unfoldable` there, ...
```

It says: "take it out of `unfolding` and use a lemma, or mark it `unfoldable` where it is declared".

**Change `abbrev pub larger` to `pub larger`.** Now `check-larger` in the same file (9.8) is rejected, asking you to write `unfolding larger`. The proofs of chapters 11 and 12 that use the tactic `grind` fail as well:

```
src/Specs.antt:25:21: NoProofFound: in `larger-is-max`: ... `grind` found no proof.
  It did not look into `larger`, so these may not break the goal: the goal fails, where it asks for `a ≤ larger a b`, at `larger a b` = `0`, `a` = `1`
```

It means: "`grind` did not look inside `larger`, so it cannot rule out the counterexample where `larger a b` is `0` and `a` is `1`". **Tactics cannot use the insides of a hidden definition either.** Making `larger` `unfoldable pub` and adding `unfolding larger` to each proof gets them through, but then every user needs that line.

### Which to choose

- **When unsure, no mark** (or `pub`). Write the proofs that rely on the insides inside the same module with `unfolding`, and show lemmas to the outside.
- **If other modules need the insides for computation or proofs by induction**, `unfoldable pub`. `sum`, `size` and `mirror` in this chapter are proved about from another module in chapter 10, so they are `unfoldable pub`.
- **If it is just a name for a short expression and you always want its insides seen**, `abbrev pub`. Small functions like `larger`, and functions that return a proposition like `IsEven n = ...` (chapter 12), are of this kind.

**Definitions in Rattle's `specs/` are, as a rule, `abbrev pub`.** In the goals that Rattle builds from contracts, tactics can then see straight through `larger` and the like (chapter 13).

> **`antt nf` sees the insides**: `antt nf src/Basics.antt NAME` unfolds every definition, whatever its marks, and computes (it is a tool for seeing what a value is). The `unfolding` lines matter when checking (`antt check`).

## 9.4 Pattern matching and recursion

```antt
pred : ℕ → ℕ
pred zero = zero
pred (suc n) = n

unfoldable pub sum : List ℕ → ℕ
sum [] = 0
sum (x ∷ rest) = x + sum rest
```

Side by side with Rust's `match`:

```rust
fn sum(list: &[u64]) -> u64 {
    match list {
        [] => 0,
        [x, rest @ ..] => x + sum(rest),
    }
}
```

In AnTT you don't write `match`; you write **one clause per case**. The `[]` and `(x ∷ rest)` on the left side are patterns, tried from top to bottom. The variables in a pattern (`x`, `rest`) get the parts that matched. A pattern of a constructor with arguments is put in parentheses, as in `(x ∷ rest)` and `(suc n)`.

### The shapes of natural numbers and lists

What you write in a pattern is a **shape** of the type's values (a constructor; 9.5).

- Natural numbers can be treated as a type with two shapes, `zero` (0) and `suc n` (the number after `n`, that is `n + 1`). `3` is `suc (suc (suc zero))`. `pred (suc n) = n` says "the number before `n + 1` is `n`", and `pred 5` is `4`. You cannot write `0` or `n + 1` in a pattern; write `zero` and `suc n` (on the right side, `0` and `n + 1` are fine).
- Lists have two shapes, `[]` (empty) and `x ∷ rest` (the head `x` and the rest of the list `rest`). `∷` associates to the right, so `1 ∷ 2 ∷ []` is `1 ∷ (2 ∷ [])`. A literal is written with spaces inside the brackets too, as in `[ 1, 2, 3 ]`.
- A part you don't use can be matched by `_` (`head (x ∷ _)` in 9.6).

### Following the computation

Let's follow how `sum [ 1, 2, 3 ]` is computed. `[ 1, 2, 3 ]` is shorthand for `1 ∷ 2 ∷ 3 ∷ []`.

```
sum (1 ∷ 2 ∷ 3 ∷ [])
= 1 + sum (2 ∷ 3 ∷ [])        -- second clause (x = 1, rest = 2 ∷ 3 ∷ [])
= 1 + (2 + sum (3 ∷ []))
= 1 + (2 + (3 + sum []))
= 1 + (2 + (3 + 0))           -- first clause
= 6
```

Each step repeats "find the clause whose left-side pattern fits, and replace it with the right side". "Unfolding" in 9.3 is exactly this replacing.

### Write every case

As with Rust's `match`, the clauses must **cover every shape**. Delete the clause `pred zero = zero`, for example, and it is rejected with `MissingCases`; the error says which clause to add.

```
MissingCases: no clause covers the case `pred zero`, ...; write the clause `pred zero = …` (in `pred`)
```

(AnTT has no functions that fail, so you cannot give up halfway as Rust's `panic!` does.)

### Only structural recursion

Recursion is limited to **structural recursion**. A function may call itself **only on a part taken out of an argument's pattern**. Inside `sum (x ∷ rest)`, calling `sum rest` is allowed because `rest` is part of `x ∷ rest`.

The limit is there to guarantee that **every function stops**. Each call gets a smaller argument, so it eventually reaches `[]` or `zero`. If functions that never stop were allowed, you could write a definition like `loop n = loop n` that "proves anything". In fact, it is rejected with `NotStructural`:

```
NotStructural: in `loop`: write the pattern's own variable at the argument that gets smaller; ...
```

A computation whose argument does not plainly get smaller (bisection, for example) takes an extra argument counting the steps, called "fuel", and recurses structurally on the fuel (`climb` in chapter 17).

## 9.5 Making types with data

```antt
data Shape : Type 0 where
  circle : ℕ → Shape
  rect : ℕ → ℕ → Shape

area3 : Shape → ℕ
area3 (circle r) = 3 * r * r
area3 (rect w h) = w * h
```

This is the same thing as Rust's `enum`.

```rust
enum Shape {
    Circle(u64),
    Rect(u64, u64),
}
```

| Rust | AnTT |
|---|---|
| `enum Shape { ... }` | `data Shape : Type 0 where`, followed by each shape on an indented line |
| `Circle(u64)` | `circle : ℕ → Shape` ("takes one `ℕ` and makes a `Shape`") |
| `Rect(u64, u64)` | `rect : ℕ → ℕ → Shape` |
| `Shape::Circle(2)` | `circle 2` |
| `match s { Shape::Circle(r) => ..., ... }` | the clause `area3 (circle r) = ...` |

Each shape (a variant, in Rust) is called a **constructor**, and its type is written as "argument types → the type it makes". A constructor is used like a function, but it has no insides (no clauses). `circle 2` is a value that computes no further; it is there to be taken apart by pattern matching. `zero`, `suc`, `[]` and `∷` from 9.4 are all constructors too.

`area3` is the area with π approximated by 3: `area3 (circle 2)` is `12`, and `area3 (rect 3 4)` is `12`.

`Type 0` is the collection of ordinary types (chapter 7, 7.8; Lean's `Type`, Agda's `Set`). `ℕ` and `Shape` both belong to `Type 0`. Propositions are types too, so the type of a proposition is usually `Type 0` as well.

### Types that take a type argument

Like Rust's `enum Tree<A>`, a type can take a type as an argument.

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

```rust
enum Tree<A> {
    Leaf,
    Node(Box<Tree<A>>, A, Box<Tree<A>>),
}
```

- `Tree` is a binary tree. `leaf` is the empty tree, and `node l x r` is a node made of a left subtree `l`, a value `x` and a right subtree `r`.
- `(A : Type ℓ)` is the type argument, Rust's `<A>`. `Tree ℕ` is a tree of natural numbers, `Tree Bool` a tree of truth values.
- `size` counts the nodes, and `mirror` swaps left and right. Both recurse only on the subtrees `l` and `r`, so both are structural recursion.

**`{ℓ}` is a universe-level argument**, written right after the name. The level is an argument so that you can build trees not only of types in `Type 0` (such as `ℕ`) but also of `Type 1`, which has `Type 0` itself as an element, and so on. It is normally inferred, so users rarely think about it. At first it is enough to remember: "a definition that takes a type argument gets `{ℓ}` and writes `Type ℓ`".

**`{A : Type ℓ}` is an implicit argument.** An argument in braces is inferred from the other arguments, without the caller writing it. Write `size t`, and from `t : Tree ℕ` the checker knows `A = ℕ`. It is the same as calling a Rust generic function `fn size<A>(t: &Tree<A>)` as `size(&t)`.

When it cannot be inferred, you give it, as with Rust's `size::<u64>(...)`. In `size (node leaf 1 leaf)`, for example, nothing says what type of number `1` is, and it is rejected with `CannotInfer`:

```
CannotInfer: in `t4`: give it as `size {A = …}`, or put the numeral under a typed `let`
  the numeral `1` takes its meaning from the type expected here, which is not yet determined
```

`size {A = ℕ} (node leaf 1 leaf)` goes through.

## 9.6 Option and elim

```antt
head : List ℕ → Option ℕ
head [] = none
head (x ∷ _) = some x

or_zero : Option ℕ → ℕ
or_zero o = elim o [ none ↦ 0 | some v ↦ v ]
```

`Option` is the same as Rust's `Option`: a type for "there may be no value". `none` is Rust's `None`, and `some x` is `Some(x)`. `head` returns the head of a list, but an empty list has no head, so it returns `none`. It is Rust's `list.first()`.

`or_zero` returns `0` for `none` and `v` for `some v`. It is Rust's `o.unwrap_or(0)`. Here it uses not clauses but `elim`, **a case split as an expression**.

```
elim o [ none ↦ 0 | some v ↦ v ]
     ^   ^^^^^^^^   ^^^^^^^^^^
     |   first case second case
     the value to split on
```

| Rust | AnTT |
|---|---|
| `match o { None => 0, Some(v) => v }` | `elim o [ none ↦ 0 \| some v ↦ v ]` |
| `=>` | `↦` |
| `,` (between arms) | `\|` |

Written as clauses, it is the two lines `or_zero none = 0` and `or_zero (some v) = v`, with the same meaning. Clauses split on a function's arguments; `elim` splits in the middle of an expression. In chapter 13 you split on "which way the `if` went", which Rattle hands over, with `elim known.if-x-y.branch [ inl way ↦ ... | inr way ↦ ... ]`.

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

`record` is the counterpart of Rust's `struct`. Where `data` is "one of several shapes" (Rust's `enum`), `record` is a type that "has all of its fields at once".

| Rust | AnTT |
|---|---|
| `struct Point { x: u64, y: u64 }` | `record Point : Type 0 where`, followed by `x : ℕ` on indented lines |
| `Point { x: 0, y: 0 }` | `record { x = 0; y = 0 }` (separated by `;`) |
| `p.x` | `p.x` |
| `Point { x: p.x + 1, ..p }` | `record p { x = p.x + 1 }` |

`record p { x = ... }` is "a new value based on `p`, with only `x` changed". AnTT values cannot be changed, so `p` itself stays as it was. `shift origin` has `x` equal to `1` and `y` equal to `0`.

Records matter from chapter 13 on. From a function's contract, Rattle makes "a record type whose fields are the goals to prove", and a proof is written as a `record { ... }` that fills in each field.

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

`check-square : square 7 ≡ 49` is the proposition "`square 7` and `49` are equal", and `refl` is its proof. `refl` says that **both sides compute to the same value** (chapter 10 covers it in detail). It is close to `assert_eq!(square(7), 49)` in a Rust test, but it is checked when the file is checked, not at run time.

As 9.3 showed, computing needs the definition's insides to be visible.

- `square` and `sum` are not `abbrev`, so they need an `unfolding` line (in their own module, whether they are `unfoldable` does not matter).
- `larger` is an `abbrev`, so it needs no `unfolding` line.

To just see a value, you can also use `antt nf` (chapter 8, 8.3). `antt nf` computes a definition with no arguments, so give the value a name first:

```antt
total : ℕ
total = sum [ 5, 6, 7 ]
```

```sh
antt nf src/Basics.antt total   # → 18
```

`antt nf` is a tool for seeing a value; a proof by `refl` is a tool for leaving a check that the value is right. If you want a computation you checked once to be checked again whenever you change the definition later, write it down as a proof, like `check-sum`.

## Summary

- A function is written as a type signature and clauses. `cond` replaces `if`, and comparisons use functions that return a `Bool`, such as `ltb`
- A definition's insides are hidden by default. A declaration that uses them writes `unfolding f`
- `pub` shows the name, `unfoldable` lets other modules write `unfolding` too, and `abbrev` makes it unfold everywhere automatically. Rattle's `specs/` use `abbrev pub`
- Instead of `match`, write one clause per case, or `elim`. Cover every case; recursion is structural only
- `data` is Rust's `enum`, and `record` is Rust's `struct`

## Try it

1. See what happens when you delete `unfolding sum` from `check-sum`.
2. Change `unfoldable pub sum` to `pub sum`, run `antt check src`, and see which proofs in which files are rejected (put it back afterwards).
3. Add `triangle : ℕ → ℕ → Shape` to `Shape`, and `area3` is rejected with `MissingCases`. Paste in the clause the error shows to fix it.
4. Add `total : ℕ` and `total = sum [ 5, 6, 7 ]`, and compute it with `antt nf src/Basics.antt total`. Try `size {A = ℕ} (node leaf 1 leaf)` as well.
