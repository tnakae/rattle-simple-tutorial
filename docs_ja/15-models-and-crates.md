# 第 15 章 型の不変条件・モデル・クレート間の証明

> English version → [Chapter 15 Type invariants, models and proofs across crates](../docs/15-models-and-crates.md)

## 15.1 ゴーストフィールドと不変条件

[GUIDE](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#invariants-and-models) の例です。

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

- **不変条件**：`ghost even: { n % 2 ≡ 0 }` は証明の中にだけ存在するフィールドです。`Even` を作る・変えるコードはこれを証明する義務を負い、`Even` を持つコードはこれを仮定できます。
- **モデル**：`Value = { ℕ }` は「契約の中では `Even` を自然数として見る」という宣言で、`Even = { λ n. n }` は、フィールドからその数を作る関数です。だから `new` の契約は `result ≡ 0` と書けます。

この例には 2 つのゴール（`0 % 2 ≡ 0` と、モデルが 0 であること）が残りますが、既定のタクティクで閉じます。

## 15.2 3 つのクレートにまたがる証明

[`rattle/tests/programs/separate`](https://github.com/anthropics/rattle/tree/main/rattle/tests/programs/separate) は、`a` ← `b` ← `c` と依存する 3 つのクレートです。`c` の `main` が「終了ステータスは 42」と主張し、それを **他のクレートの契約だけから** 証明します。証明は本体に依存しないので、`a` の中身を書き換えても、契約が同じなら `c` の証明は検査し直さずに済みます。

### a（第 13 章）

`max` と、トレイト `Score`。

```rattle
pub trait Score {
    ghost value: { Self → ℕ };

    fn score(&self) -> u8
        ensures { result ≡ value self.now };
}
```

トレイトにはゴーストメンバー `value` を持たせ、`score` の契約をそれで書きます。実装（impl）は節を足せないので、契約はトレイトの側に書きます。

### b

`Pair<T>` と、`Score` の実装です。`specs/Lib.antt` は `a` の仕様を再公開しています。

```antt
pub from Rattle.a.specs use larger
```

他のクレートの仕様は `Rattle.クレート名.specs` から取り込めます。

### c：モデルを持つ再帰的な列挙型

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

ここが要点です。

- Rattle の `enum Tree` を、モデルによって AnTT の `data Tree` として見ています。`Box` は契約の中では透明です。
- `Score` の `value` を `specs.largest_leaf` にしたので、`tree.score()` の結果は「最大の葉」だと契約から分かります。

### 再帰の停止：サイズ

`score` は `Pair::score` → `a::best` → `Tree::score` と、クレートをまたいで自分を呼びます。total なので、止まることを示す **サイズ** を `proofs/Invariants.antt` で与えます。

```antt
abbrev pub size : Tree → ℕ
size (leaf _) = 0
size (node left right) = size left + size right + 1

abbrev pub Tree-impl-Drop-drop-size : Tree → ℕ
Tree-impl-Drop-drop-size = size

abbrev pub impl-Score-for-Tree-score-size : RefValue Tree → ℕ
impl-Score-for-Tree-score-size self = size self.now
```

### main の証明

`c/proofs/Lib.antt` の最後の部分です。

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

- `scores` は普通の AnTT の補題で、「この木の最大の葉は 41」を等式の連鎖（第 10 章の `∙` と `ap`）で示しています。
- `known.node.ensures.value` は 1 回目の `node(...)` 呼び出しの `ensures`、`known.node-tree.ensures.value` は結果を `tree` に入れた呼び出しの `ensures` です。
- `known.baseline.ensures.value` は `b::baseline()` が 1 を返すこと。41 + 1 = 42 を `omega` が示します。

## 15.3 プログラムの主張を固定する：Guarantee.antt

`c/proofs/Guarantee.antt` は、「検証結果が何を主張しているか」を `refl` で固定するファイルです。`main` から属性や節が落ちると、このファイルが通らなくなります。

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

「入出力をしない・ステータスは 42・panic しない・（ふつうの仮定のもとで）止まる」という主張です。`proofs/Lib.antt` に `mod Guarantee` を足して有効にします。

## やってみよう

1. `main` の `Tree::Leaf(41)` を `Tree::Leaf(40)` に変えると、どこが落ちるか確かめましょう。
2. `separate` をまるごと自分のモジュールに写経し、`a` の `max` の実装を `if y < x { x } else { y }` に変えてみましょう。判定の名前が `if-x-y` から変わるので `a` の証明は直す必要があります（`.dev` の出力から新しい名前をコピーするか、既定のタクティクに任せる）。一方、`max` の契約は変わらないので、`c` の証明には手を入れずに済みます。
