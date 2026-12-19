# Chapter 7 Reading AnTT: symbols, types and functions

> 日本語版はこちら → [第 7 章 AnTT の読み方](../docs_ja/07-antt-reading.md)

From here to chapter 12 you leave Rattle and learn AnTT alone. AnTT is a **proof checker** (a tool where a machine checks that the proofs you wrote are right). Rattle's contracts (what is inside `requires { ... }` and `ensures { ... }`) and everything in `specs/` and `proofs/` are written in AnTT.

This chapter is about being able to **read AnTT code aloud**. You won't write proofs yet. You learn to read the symbols and types, comparing them with Rust. The examples are in [`antt/src/Reading.antt`](../antt/src/Reading.antt) and have been checked.

## 7.1 The symbols, and how to type them

AnTT uses many Unicode symbols, with no ASCII spellings. Keep this table at hand from the start.

| Symbol | Read as | Meaning | Closest thing in Rust |
|---|---|---|---|
| `→` | to / implies | a function type, "implies" | the `->` in `fn(A) -> B` |
| `λ x. e` | lambda | a function with no name | `\|x\| e` |
| `≡` | equals | an equation (a proposition) | `==` (but a proposition, not a value) |
| `≢` | does not equal | inequality (a proposition) | `!=` |
| `ℕ` | N | the natural numbers 0, 1, 2, … | unsigned integers such as `u32` |
| `ℤ` | Z | the integers | `i32` and the like |
| `×` | and / pair | "and", a tuple | `(A, B)` |
| `⊎` | or | "or" | `enum Either { Left(A), Right(B) }` |
| `⊥` | false | a proposition that never holds | — |
| `¬` | not | negation | `!` |
| `∷` | cons | puts an element on the front of a list | — |
| `↦` | maps to (in case splits) | each case of a case split | the `=>` in `match` |
| `◌` | (an argument's place) | marks where the arguments go in an operator's name | — |
| `ℓ`, `𝓁` | level | a universe level (7.8) | — |
| `⦃ ⦄` | — | instance arguments | — |

**How to type them**: the Rattle repository comes with no input method for the symbols. Use one of these.

- With the Lean 4 extension in VS Code, you can type `\to` → `→`, `\lam` → `λ`, `\equiv` → `≡`, `\N` → `ℕ`, `\times` → `×`, `\uplus` → `⊎`, `\mapsto` → `↦`, `\ell` → `ℓ`, `\bot` → `⊥`, `\neg` → `¬`, `\le` → `≤` and `\ne` → `≠` (it works in AnTT files too).
- Copy symbols that are hard to type, such as `◌` and `𝓁`, from this table, or register them as editor snippets.

## 7.2 A function's type and definition

Side by side with a Rust function:

```rust
fn add(a: u32, b: u32) -> u32 {
    a + b
}
```

```antt
add : ℕ → ℕ → ℕ
add a b = a + b
```

In AnTT, **the type (the signature) and the definition go on separate lines**.

- Read the first line, `add : ℕ → ℕ → ℕ`, as "`add` takes two natural numbers and returns a natural number". `:` is "has the type".
- The second line, `add a b = a + b`, defines "`add` given `a` and `b` is `a + b`". Such a line is called a **clause**.

There is a knack to reading `ℕ → ℕ → ℕ`: the last `ℕ` is the result, and everything before it is an argument.

## 7.3 Applying a function: no parentheses or commas

```antt
seven : ℕ
seven = add 3 4

nested : ℕ
nested = add (add 1 2) (add 3 4)
```

| Rust | AnTT |
|---|---|
| `add(3, 4)` | `add 3 4` |
| `add(add(1, 2), add(3, 4))` | `add (add 1 2) (add 3 4)` |
| `f(g(x))` | `f (g x)` |

**You just put the function and its arguments side by side, with spaces.** Parentheses are only for grouping. Writing `add(3, 4)` as in Rust makes `(3, 4)` read as a tuple, and gives this error.

```
ExpectedRecord: a tuple is checked against `ℕ`, which is not a `×` type (in `seven`)
```

The other pitfall is spaces. In AnTT a name may contain `+` or `-`, so `a+b` is read as one name, `a+b`.

```
Scope: `a+b` is not in scope: it was read as one name; if the `+` in it belongs to the operator in scope, write `a + b` (in `add`)
```

**Always put spaces around operators.** The flip side is that names with `-` in them, such as `sum-append` and `double-two`, are common.

## 7.4 Partial application: passing only some arguments

```antt
add-ten : ℕ → ℕ
add-ten = add 10
```

Given only one argument, `add` becomes a function that waits for the remaining one. `add-ten 5` is `15`. That is why `ℕ → ℕ → ℕ` can be read as `ℕ → (ℕ → ℕ)` (**currying**).

## 7.5 Functions with no name: λ

```antt
double : ℕ → ℕ
double = λ n. n * 2

twice : (ℕ → ℕ) → ℕ → ℕ
twice f x = f (f x)

forty-two : ℕ
forty-two = twice double 10 + 2
```

- `λ n. n * 2` is Rust's `|n| n * 2`. The arguments run up to the `.`.
- Read the type of `twice`, `(ℕ → ℕ) → ℕ → ℕ`, as "takes a function and a natural number". The `ℕ → ℕ` in parentheses is the type of the first argument.
- `twice double 10 + 2` is `(twice double 10) + 2`, which is `double (double 10) + 2 = 42`. **Function application binds tighter than any operator.**

## 7.6 A type with named arguments

```antt
add' : (a b : ℕ) → ℕ
add' a b = a + b
```

`(a b : ℕ) → ℕ` means the same as `ℕ → ℕ → ℕ`. The difference is that the arguments have names, and **those names can be used in the type that follows**. That matters for propositions, in 7.9.

## 7.7 Implicit arguments `{ }`

```antt
first {ℓ} : {A : Type ℓ} → A → A → A
first a b = a

first-of-bools : Bool
first-of-bools = first true false
```

This is the counterpart of Rust's generic `fn first<T>(a: T, b: T) -> T`.

- `{A : Type ℓ}` is an **implicit argument**: it takes a type `A`, but the caller doesn't write it (it is inferred). Call `first true false`, and `A` is inferred to be `Bool`.
- `Type ℓ` is a collection of types (7.8). Read `A : Type ℓ` as "`A` is a type".
- The `{ℓ}` right after the name is a **level** argument (7.8).

## 7.8 The type of types: `Type 0` and levels

In AnTT, types are values too, and types have types. The type of an ordinary type is `Type 0`, as in `ℕ : Type 0` and `Bool : Type 0`. `Type 0` itself belongs to `Type 1`. These 0, 1, … are called **levels**.

At first it is enough to remember two things.

- Ordinary types and propositions you make yourself are in `Type 0`.
- A general definition that takes types as arguments gets `{ℓ}` after its name, as in `first {ℓ} : {A : Type ℓ} → ...`, so that it works at any level.

The `{𝓁}` that appears in Rattle proofs is the same kind of level argument, and it is only taken and passed on (chapter 13).

## 7.9 Propositions are types too

This is the heart of AnTT (and of proof assistants such as Lean).

```antt
add-zero : (n : ℕ) → n + 0 ≡ n
add-zero n = omega

lt-le : (a b : ℕ) → a < b → a ≤ b
lt-le a b h = omega
```

- `n + 0 ≡ n` is a **proposition** (a claim that may be true), and AnTT treats it as a **type**.
- A **value** of that type is a **proof** of the proposition.
- Read `(n : ℕ) → n + 0 ≡ n` as "for every natural number `n`, `n + 0 ≡ n`". It uses a named argument from 7.6, and the type after it depends on `n`.
- The proof `add-zero` is a **function** that takes `n` and returns a proof of `n + 0 ≡ n`. Here `omega` (a tactic that solves arithmetic automatically, chapter 11) makes that proof.
- The `→` in `a < b → a ≤ b` is "implies". Read it as "a function that takes a proof `h` of `a < b` and returns a proof of `a ≤ b`".

| In words of logic | AnTT type | What a proof (a value) of it is |
|---|---|---|
| for every `x`, `P x` | `(x : A) → P x` | a function that takes `x` and returns a proof of `P x` |
| `P` implies `Q` | `P → Q` | a function that takes a proof of `P` and returns a proof of `Q` |
| `P` and `Q` | `P × Q` | a pair of proofs `(p, q)` |
| `P` or `Q` | `P ⊎ Q` | `inl p` or `inr q` |
| there is an `x` with `P x` | `(x : A) × P x` | a pair `(the value of x, a proof of P x)` |
| `a` and `b` are equal | `a ≡ b` | `refl`, when they compute to the same thing |
| false | `⊥` | (there is none) |

Rattle's contracts read exactly this way. Read the contract of `find` from chapter 3.

```rattle
ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
```

"`result ≡ None` **implies** that, **for every** natural number `i`, item `i` of `items` is **not** `Some key`." In other words, "if it answered that it found nothing, there really is nothing anywhere".

## 7.10 Checking by computation

```antt
check-seven : seven ≡ 7
unfolding seven add
check-seven = refl

check-forty-two : forty-two ≡ 42
unfolding forty-two twice double
check-forty-two = refl
```

`refl` is the proof that both sides compute to the same thing. By default **the insides of AnTT definitions are hidden**, so the definitions the computation uses are listed on the `unfolding` line (chapter 8 explains this in detail).

## 7.11 Comparing with Lean 4

AnTT shares much of its way of thinking with Lean 4. Both are built on dependent types, write proofs as terms, and use inductive types and induction. The tactic names `omega`, `simp` and `grind` are the same as Lean's too. On the other hand, **its syntax is closer to Agda's**, and its core is cubical type theory. If you know Lean, watch for the differences below.

### The same examples side by side

Lean 4 comes first, then AnTT. The Lean side is in [`lean/Compare.lean`](../lean/Compare.lean), checked with Lean 4.37.1 (`lean Compare.lean`; Lean can be installed with [elan](https://github.com/leanprover/elan)). The AnTT side is in `antt/src/` of this tutorial.

**Functions**

```lean
def add (a b : Nat) : Nat := a + b
def double : Nat → Nat := fun n => n * 2
```

```antt
add : ℕ → ℕ → ℕ
add a b = a + b

double : ℕ → ℕ
double = λ n. n * 2
```

**A recursive function**

```lean
def sum : List Nat → Nat
  | [] => 0
  | x :: rest => x + sum rest
```

```antt
unfoldable pub sum : List ℕ → ℕ
sum [] = 0
sum (x ∷ rest) = x + sum rest
```

**A proof by induction**

```lean
theorem sum_append (xs ys : List Nat) : sum (xs ++ ys) = sum xs + sum ys := by
  induction xs with
  | nil => simp [sum]
  | cons x xs ih => simp [sum, ih, Nat.add_assoc]
```

```antt
sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
sum-append [] ys = omega
sum-append (x ∷ xs) ys = omega (sum-append xs ys)
```

Lean starts an induction with `by induction`, but AnTT has neither `by` nor `induction`. **You write one clause per case, and use the recursive call `sum-append xs ys` as the induction hypothesis.** Lean can be written the same way too, with a theorem as a recursive function (`sum_append'` in `Compare.lean`).

**if and case splits**

```lean
def larger (x y : Nat) : Nat := if x < y then y else x

theorem larger_comm (a b : Nat) : larger a b = larger b a := by
  unfold larger
  split <;> split <;> omega
```

```antt
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x

larger-comm : (a b : ℕ) → larger a b ≡ larger b a
larger-comm a b = grind_qf
```

**Existence**

```lean
def IsEven (n : Nat) : Prop := ∃ k, n = k + k
example : IsEven 6 := ⟨3, rfl⟩
```

```antt
abbrev pub IsEven : ℕ → Type 0
IsEven n = (k : ℕ) × (n ≡ k + k)

six-is-even : IsEven 6
six-is-even = (3, refl)
```

### Correspondence table

| Lean 4 | AnTT | Note |
|---|---|---|
| `def f (a b : Nat) : Nat := e` | two lines, `f : ℕ → ℕ → ℕ` and `f a b = e` | the type and the definition are separate |
| `fun x => e` | `λ x. e` | |
| `Nat` | `ℕ` (imported from `Prim.Native.Nat`) | nothing is imported automatically |
| `theorem` / `example` | just a named definition | there is no `example`; everything has a name |
| `by tac` | none. A tactic is a term written in place: `omega`, `grind`, `simp L t` | there are no tactic "scripts" |
| `induction x with ...` | split into clauses, and use the recursive call as the hypothesis | tactics don't do induction |
| `Prop` | `Type 0` | there is no `Prop` |
| `a = b` | `a ≡ b` | equality is a "path" (cubical type theory) |
| `rfl` | `refl` (imported from `std.Path`) | |
| `Eq.symm h`, `h₁.trans h₂`, `congrArg f h` | `sym h`, `h₁ ∙ h₂`, `ap f h` | |
| `∧`, `∨`, `∃ x, P x`, `True`, `False` | `×`, `⊎`, `(x : A) × P x`, `Unit {0}`, `⊥` | `×` is flat: `A × B × C` is a triple |
| `⟨a, b⟩`, `h.1`, `h.2` | `(a, b)`, `h.0`, `h.1` | indices start at 0 |
| `match x with \| ...` | clauses, or `elim x [ p ↦ a \| q ↦ b ]` | |
| `if c then a else b` | `cond c a b` | |
| the pattern `n + 1` | `suc n` | patterns can't be `n + 1` or `0` (write `zero`) |
| `unfold f`, `simp [f]` | the line `unfolding f` below the signature | **definitions are opaque by default** |
| `@[reducible] def` | `abbrev` | |
| `import M` / `open M` | `from M use a, b` | names are imported one by one |
| operator names in the `_+_` style | `◌+◌` | |
| `sorry` | `?` (a hole), checked with `antt check --allow-holes` | |
| `#check`, `#eval` | `antt type FILE NAME`, `antt nf FILE NAME` | |
| `termination_by` | none. Only structural recursion (use fuel) | see `climb` in chapter 17 |

For a finer comparison, see "Habits to drop" in [`skills/antt/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/antt/SKILL.md#habits-to-drop) and §1 of [`antt/docs/primer.md`](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md).

## Try it

1. Change `add a b = a + b` in `Reading.antt` to `add a b = a+b`, and see the error from 7.3.
2. Guess the value of `twice add-ten 1`, then add `total : ℕ` and `total = twice add-ten 1` and check it with `antt nf src/Reading.antt total`.
3. Read `(a b c : ℕ) → a ≤ b → b ≤ c → a ≤ c` aloud, and prove it with `omega`.
