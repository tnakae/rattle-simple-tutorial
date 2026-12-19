# Chapter 14 Loops and invariants

> 日本語版はこちら → [第 14 章 ループと不変条件](../docs_ja/14-loops.md)

Proving a loop means giving it an **invariant** (a fact that holds at the head of every iteration). A `while` or `loop` in a `#[total]` function is also given a **measure** (a natural number that goes down with every iteration). Both are written in `proofs/Invariants.antt`.

The examples of this chapter are taken from [`rattle/docs/REFERENCE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md#a-loop) and [`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md#a-whole-crate).

## 14.1 Copying out: counting (a `for` loop)

Call the crate `spikes`. `specs/Lib.antt`:

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from native.Bool use ltb
from std.Bool use cond
from std.List use List, [], ◌∷◌

abbrev pub above : ℕ → List ℕ → ℕ
above _ [] = 0
above limit (x ∷ rest) = cond (ltb limit x) 1 0 + above limit rest
```

`src/lib.rt`:

```rattle
#[total]
fn count_above(readings: &[u32], limit: u32) -> usize
    ensures { result ≡ specs.above limit readings.now }
{
    let mut count = 0;
    for &x in readings {
        if x > limit {
            count += 1;
        }
    }
    count
}
```

The body is the same as `count_above`, which you ran as ordinary Rust in chapter 4, 4.1. The only difference is the two lines `#[total]` and `ensures`. `readings: &[u32]` is seen inside contracts as `readings.now : List ℕ`.

## 14.2 proofs/Invariants.antt

```antt
from RattleGenerated.Prelude use ThisTarget
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.spikes.crate.given use count_above-given
from Rattle.spikes.specs use above
from Prim.Native.Nat use ℕ, ◌+◌, ◌-◌, ◌≤◌
from native.List use length, take
from std.Path use ◌≡◌

abbrev pub count_above {𝓁} : count_above-given {𝓁, _}
count_above = record {
  loop-x = λ now. (now.count + above now.limit now.x-iterator ≡ above now.limit now.readings.now) × (now.count + length now.x-iterator ≤ length now.readings.now);
}
```

How to read it:

- The second line of the standard opening is `mod invariants`. The type to answer is `FunctionName-given` in `Rattle.CRATE.crate.given`.
- A loop is named after **the variable of a `for`** (here `x`) or **the first variable the condition of a `while` reads**. Here it is `loop-x`. With a label, `'scan: while`, it is `scan`.
- `now` is all the variables at the head of the loop. `now.count` is the counter, `now.x-iterator` is **the rest of the list not processed yet**, and `now.readings.now` is the value the `&` points to.
- From the first half of the invariant, "the count so far + the count of the rest = the count of the whole", the `ensures` follows when the loop is left (the rest is empty). The second half is used to show that `count += 1` doesn't overflow.

**A loop that walks through a slice or a `Vec` with `for` is the easiest shape to prove.** If the specification is written as recursion on the list, the invariant "processed + rest = whole" can be written as it is.

`proofs/Lib.antt` has only the default-tactic line.

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

With that, every goal is proved by the default tactic.

## 14.3 The goals a loop makes

Each loop makes goals like these (`i` is the loop's name).

| Goal | What it says |
|---|---|
| `loop-i-init` | the invariant holds before entering |
| `loop-i-preserved` | it still holds after one iteration |
| `loop-i-smaller` | the measure goes down (when total) |
| `overflow_add-count` and the like | the operations in the body |
| `returns` | the `ensures` follows from the invariant on leaving and the negated condition |

An example answered by hand, with no default tactic, is in [`compiler/proving/proof-terms/tests/examples/scalars/ranges/proofs/Lib.antt`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/proof-terms/tests/examples/scalars/ranges/proofs/Lib.antt).

```antt
pub skip_to {𝓁} : skip_to-needs {𝓁}
skip_to = record {
  loop-cursor-init = λ _. tt;
  overflow_add-at = λ known. omega (known.loop-cursor-test.is, known.ranges.end);
  loop-cursor-preserved = λ _. tt;
  loop-cursor-smaller = λ known. omega known.loop-cursor-test.is;
}
```

`known.loop-cursor-test.is` is the fact "the loop's condition was true", and `known.ranges.end` is the fact from the type that "`end` is in the range of `u32`".

## 14.4 Copying out: linear search (`while` and a measure)

Call the crate `sift`. `src/lib.rt`:

```rattle
#![targets("x86_64-linux")]

ghost { from native.List use get_elem? as item_at };

#[total]
pub fn find(items: &[u32], key: u32) -> Option<usize>
    ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
    ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
{
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}
```

- `#![targets("x86_64-linux")]` declares the targets this crate supports (this is the only target for now). It builds without this line too, but then goals have to be proved for a 32-bit `usize` as well.
- `ghost { from ... use ... };` brings in AnTT names used inside contracts.
- Clauses can be named, as in `ensures hit { ... }`.

`proofs/Invariants.antt` (it is a `while`, so it needs a measure too):

```antt
abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
```

- The invariant: "`key` doesn't appear before `i`"
- The measure: "the length left". Inside a measure, a `&` variable is written without `.now`, as `now.items`

The default tactic doesn't close the `miss` clause, so it is answered by hand.

```antt
from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.sift.crate.needs use find-returns-clause-miss-goal

pub ruleset default_tactic = (auto, append-nil, append_assoc)

pub find-returns-clause-miss {𝓁} : find-returns-clause-miss-goal {𝓁}
find-returns-clause-miss known _ i found = grind (elements, known.loop-i.invariant i)
```

To answer a single goal, use the name `FunctionName-GoalName`, with the type `FunctionName-GoalName-goal` from `needs`. The goal of the first, unnamed clause is `returns`, and the goal of the named clause `miss` is `returns-clause-miss`.

(The four arguments `known`, `_`, `i` and `found` are there because the goal has the shape "`result ≡ None` implies that, for every `i`, …". Copy the exact arguments, and the list of names to import, from the output of `.dev`. The complete import lines for this section are in [SKILL.md](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md#a-whole-crate).)

## 14.5 Getting invariants right

- **A loop remembers only what its invariant says.** Write ranges such as `low ≤ high`, lengths that don't change, and relations between variables too
- When an invariant is too weak, `omega` / `grind` show counterexamples with impossible values. When it is too strong, `preserved` doesn't go through
- Tactics don't do induction. Prove properties of the specification yourself (lemmas like `below-append` in chapter 12), and add them to `default_tactic`
- A weak specification still lets proofs go through. Break the body on purpose and check that the build fails

## Try it

1. Which goal is left if you delete the second half of the invariant of `count_above`? (The overflow of `count += 1`.)
2. See what you are told if you delete the measure of `find`.
3. Copy out `small` (the example that uses `below`) from SKILL.md too. Try whether `below-append` from chapter 12 needs to be added to `default_tactic`.
