# Chapter 15 Type invariants, models and proofs across crates

> 日本語版はこちら → [第 15 章 型の不変条件・モデル・クレート間の証明](../docs_ja/15-models-and-crates.md)

## 15.1 Ghost fields and invariants

The example from the [GUIDE](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#invariants-and-models):

```rattle
use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    #[total]
    pub fn new() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }
}
```

- **An invariant**: `ghost even: { n % 2 ≡ 0 }` is a field that exists only in proofs. Code that makes or changes an `Even` takes on the obligation to prove it, and code that holds an `Even` may assume it.
- **A model**: `Value = { ℕ }` declares that inside contracts an `Even` is seen as a natural number, and `Even = { λ n. n }` is the function that makes that number from the fields. That is why the contract of `new` can be written `result ≡ 0`.

This example leaves two goals (`0 % 2 ≡ 0`, and that the model is 0), and the default tactic closes them.

## 15.2 A proof across three crates

[`rattle/tests/programs/separate`](https://github.com/anthropics/rattle/tree/main/rattle/tests/programs/separate) is three crates that depend on each other as `a` ← `b` ← `c`. `main` in `c` claims "the exit status is 42", and that is proved **only from the contracts of the other crates**. The proof doesn't depend on the bodies, so if you rewrite the insides of `a` while keeping its contracts, the proof of `c` needn't be checked again.

### a (chapter 13)

`max`, and the trait `Score`.

```rattle
pub trait Score {
    ghost value: { Self → ℕ };

    fn score(&self) -> u8
        ensures { result ≡ value self.now };
}
```

The trait is given a ghost member `value`, and the contract of `score` is written with it. An implementation (impl) can't add clauses, so contracts go on the trait's side.

### b

`Pair<T>` and an implementation of `Score`. `specs/Lib.antt` re-exports the specification of `a`.

```antt
pub from Rattle.a.specs use larger
```

The specification of another crate is imported from `Rattle.CrateName.specs`.

### c: a recursive enum with a model

`c/specs/Lib.antt`:

```antt
from Prim.Native.Nat use ℕ
from Rattle.b.specs use larger

pub data Tree : Type 0 where
  leaf : ℕ → Tree
  node : (left right : Tree) → Tree

abbrev pub largest_leaf : Tree → ℕ
largest_leaf (leaf x) = x
largest_leaf (node left right) = larger (largest_leaf left) (largest_leaf right)
```

`c/src/main.rt`:

```rattle
use b::{Pair, Score};
use core::marker::Model;

#[derive(Drop)]
#[total]
enum Tree {
    Leaf(u8),
    Node(Box<Pair<Tree>>),
}

impl Model for Tree {
    ghost Value = { specs.Tree };
    ghost Leaf = { specs.leaf };
    ghost Node = { λ pair. specs.node pair.0 pair.1 };
}

impl Score for Tree {
    ghost value = { specs.largest_leaf };

    #[total]
    fn score(&self) -> u8 {
        match self {
            Tree::Leaf(x) => *x,
            Tree::Node(pair) => pair.score(),
        }
    }
}

#[total]
fn node(left: Tree, right: Tree) -> Tree
    ensures { result ≡ specs.node left right }
{
    Tree::Node(Box::new(Pair::new(left, right)))
}

#[total]
fn main() -> u8
    ensures { result ≡ 42 }
{
    let tree = node(node(Tree::Leaf(7), Tree::Leaf(41)), Tree::Leaf(9));
    tree.score() + b::baseline()
}
```

The key points:

- The Rattle `enum Tree` is seen, through its model, as the AnTT `data Tree`. `Box` is transparent inside contracts.
- `value` of `Score` is set to `specs.largest_leaf`, so the contract tells you that the result of `tree.score()` is "the largest leaf".

### Stopping recursion: sizes

`score` calls itself across crates: `Pair::score` → `a::best` → `Tree::score`. It is total, so a **size** that shows it stops is given in `proofs/Invariants.antt`.

```antt
abbrev pub size : Tree → ℕ
size (leaf _) = 0
size (node left right) = size left + size right + 1

abbrev pub Tree-impl-Drop-drop-size : Tree → ℕ
Tree-impl-Drop-drop-size = size

abbrev pub impl-Score-for-Tree-score-size : RefValue Tree → ℕ
impl-Score-for-Tree-score-size self = size self.now
```

### The proof of main

The last part of `c/proofs/Lib.antt`:

```antt
scores : (inner tree : Tree)
    → inner ≡ specs.node (specs.leaf 7) (specs.leaf 41)
    → tree ≡ specs.node inner (specs.leaf 9)
    → largest_leaf tree ≡ 41
scores _ _ inner-is tree-is = ap largest_leaf (tree-is ∙ ap (λ it. specs.node it (specs.leaf 9)) inner-is)

pub main {𝓁} : needs.main-needs {𝓁}
main = record {
  overflow_add-result = λ known.
      omega only (known.score.ensures.value ∙ scores _ _ known.node.ensures.value known.node-tree.ensures.value, known.baseline.ensures.value);
  returns = λ known.
      omega only (known.score.ensures.value ∙ scores _ _ known.node.ensures.value known.node-tree.ensures.value, known.baseline.ensures.value);
}
```

- `scores` is an ordinary AnTT lemma that shows "the largest leaf of this tree is 41" with a chain of equations (`∙` and `ap` from chapter 10).
- `known.node.ensures.value` is the `ensures` of the first call `node(...)`, and `known.node-tree.ensures.value` is the `ensures` of the call whose result goes into `tree`.
- `known.baseline.ensures.value` is that `b::baseline()` returns 1. `omega` shows 41 + 1 = 42.

## 15.3 Pinning down the program's claim: Guarantee.antt

`c/proofs/Guarantee.antt` is a file that pins down, with `refl`, what the verification result claims. If an attribute or a clause disappears from `main`, this file stops going through.

```antt
from RattleGenerated.Prelude use ThisTarget
mod Guarantee ⦃this_target : ThisTarget⦄ where

from Rattle.c.contracts use main-guarantee
from RattleGuarantees.Guarantee use NoIo, usual_assumptions
from std.Bool use false
from std.Option use none, some
from std.Path use refl, ◌≡◌

its_claim {𝓁} : main-guarantee {𝓁} ≡ λ _. record {
  always = NoIo;
  ensures = λ status _. status ≡ 42;
  may_panic = false;
  total = some usual_assumptions;
  detaches = false;
  limit = none;
}
its_claim = refl
```

The claim is: "it does no input or output, the status is 42, it doesn't panic, and it stops (under the usual assumptions)". Turn it on by adding `mod Guarantee` to `proofs/Lib.antt`.

## Try it

1. Change `Tree::Leaf(41)` in `main` to `Tree::Leaf(40)`, and see what fails.
2. Copy out the whole of `separate` into your own module, and change the implementation of `max` in `a` to `if y < x { x } else { y }`. The name of the test changes from `if-x-y`, so the proof of `a` needs fixing (copy the new name from the output of `.dev`, or leave it to the default tactic). But the contract of `max` doesn't change, so the proof of `c` needs no changes.
