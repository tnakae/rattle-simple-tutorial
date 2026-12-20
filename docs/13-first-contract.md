# Chapter 13 A first contract and proof

> 日本語版はこちら → [第 13 章 最初の契約と証明](../docs_ja/13-first-contract.md)

Back to Rattle. The subject is `max` from [`rattle/tests/programs/separate/a`](https://github.com/anthropics/rattle/tree/main/rattle/tests/programs/separate/a), whose proofs go through in the CI of the Rattle repository. Make a package called `mymax/` in your own module (`myproj/` from chapter 1, 1.4) and copy it out. Upstream the crate is called `a`; here it is named `mymax` so the folder says what it holds. The crate is named after the BUILD rule, `mymax`, and that name appears in the module names `Rattle.mymax....` in proofs, where upstream has `Rattle.a....`.

> **What has been checked**: everything in this chapter, 13.8 included, has been checked by the Rattle compiler on x86-64 Linux (the Rattle repository as of 2026-12-17, Bazel 9.3.1) in `myproj/mymax/`: `bazel build //mymax` exits with 0, the two `.dev` commands of 13.7 work, exercise 1 is rejected, and exercise 2 passes.

```
myproj/
└── mymax/
    ├── BUILD.bazel
    ├── src/lib.rt
    ├── specs/Lib.antt
    └── proofs/Lib.antt
```

## 13.1 BUILD.bazel

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "mymax",
)
```

(Inside the Rattle repository it is `load("//bazel:rules.bzl", ...)`. A module outside adds `@rattle//`.)

## 13.2 src/lib.rt: code and contract

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

- `#[total]`: the promise that it doesn't panic and always stops.
- `ensures { ... }`: what holds on return. Inside is an AnTT proposition; `result` is the result, and `x` and `y` are seen as natural numbers.
- `specs.larger`: a definition exported by `specs/Lib.antt` of this crate. Contracts can't call Rattle functions, so the vocabulary (the specification) is written in AnTT in `specs/`.

## 13.3 specs/Lib.antt: the specification

```antt
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

It is the same as what you wrote in chapter 9. It is `abbrev pub`, so contracts can refer to it and tactics can see through it.

## 13.4 The goals generated

The compiler checks `max`, settles memory safety and the like itself, and leaves the **goals to prove**. For `max` one is left: the goal `returns`, "the result satisfies the `ensures`".

The goals of each function are generated together as a record type, `needs.max-needs`. **Proving a function means making a value of this record.**

## 13.5 proofs/Lib.antt: the proof

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.mymax.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record { returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ] }
```

Let's read it line by line. First, three pieces of notation that Part II didn't cover.

- `mod proofs ⦃this_target : ThisTarget⦄ where`: makes the rest of this file one unit (a section) with an argument `this_target`. `⦃ ⦄` is an "instance argument", passed automatically without the caller writing it. You needn't worry about what is inside; copy these two lines every time, as **the standard opening of a proof file**.
- `{𝓁}`: the level argument of chapter 7, 7.8. It is only taken and passed straight on to `needs.max-needs {𝓁}`.
- `record { returns = ... }`: a record value, from chapter 9. `needs.max-needs` is a record type whose fields are named after the goals, so you put a proof in each field.

| Line | Meaning |
|---|---|
| the first 2 lines | The standard opening. Contracts take the target machine (`ThisTarget`) as an argument, so proof files start this way. The name after `mod` is `proofs` in `Lib.antt` |
| `use Rattle.mymax.crate.needs as needs` | The module of goals the compiler generated. `mymax` is the crate's name |
| `pub max {𝓁} : needs.max-needs {𝓁}` | The answer to all the goals of the function `max`. Giving it the same name as the function is how it is recognized as the answer |
| `record { returns = ... }` | fills in the goal `returns` |
| `λ known. ...` | `known` is packed with the facts known up to that point |
| `known.if-x-y.branch` | which way `if x < y` went: a `⊎` of `inl` (the then side) or `inr` (the else side) |
| `elim ... [ inl way ↦ grind_qf \| inr way ↦ grind_qf ]` | closes each branch with `grind_qf`. The same shape as chapter 11, 11.6 |

The names inside `known` (such as `if-x-y`) are given by the compiler following fixed rules. **Don't guess names; copy them from the output.** The rules are gathered in [`compiler/proving/derivation/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/derivation/README.md#what-a-goal-knows).

| Step | Name in `known` | Fields inside |
|---|---|---|
| the entry to the function | `args`, `requires` | each argument, each clause |
| a function call | the function's name and the variable that receives the result: `isqrt-r` | `result`, `ensures` |
| an operator | the variable that receives the value: `sum` | `result`, `is` |
| a test | `if-done`, `loop-i-test` | `is` |
| branches that joined | `if-done` | the places that changed, `branch` |
| a loop | `loop-i` | the places that changed, `invariant` |
| `prove!` | `prove` | its claim |

## 13.6 Leaving it to the default tactic

Instead of answering goals one by one, write this one line in `proofs/Lib.antt`, and the default tactic (`grind_qf`, then `grind`) is tried on every goal you haven't answered.

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

For something the size of `max`, this alone gets the proof through. To add lemmas of your own, make it a ruleset.

```antt
pub ruleset default_tactic = (auto, my_lemma)
```

**In real work, put the default tactic in first, and answer by hand only the goals that are left.**

## 13.7 The work loop

```sh
bazel run //mymax:mymax.dev                 # check what changed, and show the goals left
bazel run //mymax:mymax.dev -- --only max   # max only
bazel build //mymax                         # finishing: exit 0 means verified
```

For each goal left, `.dev` shows the facts you can use and a template answer you can paste in. You can write `?` partway through a proof (as in AnTT, it shows what is needed there). When the output is long, narrow it down with `grep -E '^error|^    goal'`.

## Try it

1. Change `if x < y { y } else { x }` to `if x < y { x } else { y }` (which gives the minimum), and see that the build is **rejected**. Checking that breaking it makes it fail matters as much as seeing the proof go through.
2. Delete `max` from `proofs/Lib.antt`, leaving only the default-tactic line, and see whether it still goes through.
3. Copy out `Tally` (13.8) from the same crate as well.

## 13.8 Extra: a type with a model

The same `separate/a` also has a struct, `Tally`, that is seen as a number inside contracts (more in chapter 15).

```rattle
use core::marker::Model;

#[derive(Drop)]
#[total]
pub struct Tally {
    count: u8,
}

impl Model for Tally {
    ghost Value = { ℕ };
    ghost Tally = { λ count. count };
}

impl Tally {
    #[total]
    pub fn new(count: u8) -> Tally
        ensures { result ≡ count }
    {
        Tally { count }
    }

    #[total]
    pub fn count(&self) -> u8
        ensures { result ≡ self.now }
    {
        self.count
    }
}
```

```antt
from std.Path use refl

pub impl-Tally-new {𝓁} : needs.impl-Tally-new-needs {𝓁}
impl-Tally-new = record { returns = λ _. refl }

pub impl-Tally-count {𝓁} : needs.impl-Tally-count-needs {𝓁}
impl-Tally-count = record { returns = λ known. grind_qf }
```

Add these proofs to the `proofs/Lib.antt` of 13.5. Put the line `from std.Path use refl` with the `from` lines at the top (below `from std.Logic use inl, inr`), not at the end of the file. In AnTT a `from` line stands at the top of its file, above every declaration; added at the end, it is refused with `a `from` line stands at the top of its file`.

The answer for a method is named `impl-TypeName-methodName`.
