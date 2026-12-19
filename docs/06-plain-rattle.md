# Chapter 6 How Rattle differs from Rust

> 日本語版はこちら → [第 6 章 Rust と Rattle の違い](../docs_ja/06-plain-rattle.md)

The Rust syntax from chapters 2 to 4 works in Rattle as it is. This chapter gathers in one place **what stays the same, what is added and what changes**. Whenever you are unsure, come back to the tables here.

## 6.0 Three ways of writing

Rattle code can be written in two ways (dialects). Side by side with ordinary Rust:

| | Rust | Rattle's Rust dialect (chapter 5) | Plain Rattle (from this chapter on) |
|---|---|---|---|
| Files | `.rs` | `.rt` with `#![dialect(Rust)]`, or `.rs` | `.rt` with nothing added |
| Syntax | — | almost the same as Rust | Rust syntax + extra syntax for contracts and so on (6.1) |
| Overflow, an index out of range | panics at run time (or wraps) | panics at run time | **you prove it doesn't happen** (6.2) |
| Throwing away a type you defined | free | free | needs `#[derive(Drop)]` (6.3) |
| Input and output such as `println!` | free | free (`main` is `#[unconfined]` by default) | only in functions marked `#[unconfined]` (6.4) |
| What is guaranteed | type safety and memory safety (outside `unsafe`) | no undefined behaviour (proved, inside `unsafe` too) | no undefined behaviour, plus **what the contracts say** |
| Panics | unwind | don't unwind: the process stops at once (`SIGILL`) | the same. In `#[total]` code, you prove they don't happen |

The two dialects can call each other. You can run existing Rust code in the dialect, then move only the parts you want to prove into plain Rattle.

## 6.1 Syntax that Rattle adds

These are almost all the pieces of syntax that plain Rattle **adds** to Rust. What is inside the braces `{ ... }` is an **AnTT expression** (from chapter 7), not Rust, and is never run.

| Syntax | Example | Meaning | More in |
|---|---|---|---|
| `requires { P }` | `requires { length all.now ≡ 4 }` | a precondition. The caller proves `P` | 6.2 |
| `ensures { Q }`, `ensures name { Q }` | `ensures { result ≡ specs.larger x y }` | a postcondition. `Q` holds on return | chapter 13 |
| `#[total]`, `#[never_panics]`, `#[unconfined]` | `#[total] pub fn max(...)` | promises about what a function does | 6.4 |
| `#![total]` | at the top of a file | the default for the whole crate | 6.4 |
| a `ghost` field | `ghost even: { n % 2 ≡ 0 },` | an invariant that exists only in proofs | chapter 15 |
| a `ghost` member (of a trait) | `ghost value: { Self → ℕ };` | a value for proofs, to write contracts with | chapter 15 |
| `ghost { from M use a, b };` | `ghost { from Rattle.roots.specs use IsRoot };` | brings in AnTT names used in contracts | chapters 14, 17 |
| `impl Model for T { ghost Value = { .. }; .. }` | `ghost Value = { ℕ };` | what this type is seen as inside contracts | chapter 15 |
| `prove! { P };` | `prove! { r ≡ 42 };` | claims one fact partway through a body (never run) | chapter 17 |
| `#![targets("x86_64-linux")]` | at the top of a file | the targets supported (this is the only one for now) | chapter 14 |
| `specs.name` | `specs.larger x y` | an AnTT definition in `specs/` of your own crate | chapter 13 |

Two folders are added too.

| Folder | What it holds |
|---|---|
| `specs/` | the definitions (specifications) the contracts use, written in AnTT |
| `proofs/` | proofs, written in AnTT |

> Symbols used in contracts, such as `→` (implies), `≡` (equals), `λ` (a function with no name) and `ℕ` (the natural numbers), are explained one by one in chapter 7. For now it is enough to think of what is inside `{ }` as another language.

### What Rust has and Rattle doesn't

From ["What is missing" in the GUIDE](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#what-is-missing), the items that matter for this tutorial:

- `static mut`, `union`, `asm!`, `include_bytes!`, procedural macros, build scripts and a package manager (Bazel is used instead of Cargo)
- some of the rarer methods of the standard library
- unwinding (a panic stops the process at once)
- targets other than x86-64 Linux

## 6.2 Operators create proof obligations

Plain Rattle doesn't check for overflow or out-of-range accesses at run time. It makes a goal: **prove that it doesn't happen** ([GUIDE](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#operators-need-proofs)).

| What you wrote | What you prove | Example goal name |
|---|---|---|
| `a + b`, `a - b`, `a * b` | it doesn't overflow | `overflow_add-sum` |
| `a / b`, `a % b` | `b` isn't 0 | `nonzero_div-q` |
| `a[i]` | `i` is in range | `in_bounds-a` |
| `n as u8` | the value fits | `cast-small` |
| an operation on `f64` | the result isn't NaN | `not_nan_add-x` |

Goals are named after the variable that receives the value. The next function, for example, is quoted from [`compiler/proving/proof-terms/tests/examples/scalars/ranges`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/proof-terms/tests/examples/scalars/ranges/src/lib.rt), which CI checks.

```rattle
fn third(all: &[u8]) -> u8
    requires { length all.now ≡ 4 }
{
    all[2]
}
```

`all[2]` has to be in range. The precondition `requires { length all.now ≡ 4 }` is what guarantees it. On the proof side (`proofs/Lib.antt`), the goal `in_bounds-all` is answered with `omega`.

```antt
pub third {𝓁} : third-needs {𝓁}
third = record { in_bounds-all = λ known. omega known.requires }
```

`known.requires` is the fact "the length is 4", and from it `omega` derives `2 < 4`. Chapter 13 explains how to read this in detail. For now it is enough to remember: one operator makes one goal, and you answer it with a proof.

When you want wrapping, use methods such as `wrapping_add`.

## 6.3 Types are linear by default

Rattle's types come in three kinds.

- **Linear (the default)**: a value must be consumed exactly once. It is an error for it to vanish by going out of scope
- **`Drop`**: as with ordinary Rust types, it is dropped when it goes out of scope
- **`Copy`**: it can be copied freely

So to use a struct you defined as you would in Rust, add `#[derive(Drop)]`.

```rattle
#[derive(Drop)]
struct Pause {
    is_over: bool,
}
```

Type parameters are linear by default too, so generic code that throws away a `T` needs the bound `T: Drop`. For a closure it is `impl Fn(u8) + Drop`, and for a trait object `Box<dyn S + Drop>`.

## 6.4 Attributes promise what a function does

| Attribute | Meaning |
|---|---|
| none | no undefined behaviour. It may panic or loop forever |
| `#[never_panics]` | it doesn't panic |
| `#[total]` | it doesn't panic and always stops (and does no input or output) |
| `#[unconfined]` | it may do any input, output or exit (needed for `println!`) |

Writing `#![total]` for a whole crate makes every function total by default. A `while` or `loop` in a `#[total]` function is given a **measure** (a natural number that keeps going down) to show it stops (chapter 14).

A panic doesn't unwind. It stops the process at once with `SIGILL`.

## 6.5 Contracts are AnTT propositions

What is inside a contract (inside `{ ... }`) is not Rattle but an **AnTT proposition**, and it is never run. Inside contracts, Rattle values are seen as mathematical values (excerpted from the table in [`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md)).

| Code | How it looks in a contract |
|---|---|
| `u8` to `u64`, `usize` | `ℕ` (natural numbers). `-` stops at 0 |
| `i32` and the like | `ℤ`. Use operators of their own, as in `x <ℤ pos 100` |
| `bool` | `Bool`. It isn't a proposition, so write `b ≡ true` |
| `Vec<T>`, `[T; N]`, slices | `List T` |
| `x: &T` | `x.now` (the value it points to) |
| `x: &mut T` | `x.old` (before the call) and `x.new` (when the borrow ends) |
| the result | `result` |
| `f(a, b)`, `xs.len()` | `f a b`, `length xs.now`. Always put spaces around operators |

For example, the contract of `Vec::push` reads "the new vector is the old one with `value` added at the end".

```rattle
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }
```

Reading and writing contracts needs AnTT's notation and its way of thinking about propositions and proofs. So Part II leaves Rattle for a while and learns AnTT alone.

## Try it

1. In `third` from 6.2, what happens if you change the 4 in `requires` to 2? The goal for `all[2]` should no longer be provable.
2. Put a struct without `#[derive(Drop)]` in a local variable, and leave the function without using it. You get a linear-type error.
