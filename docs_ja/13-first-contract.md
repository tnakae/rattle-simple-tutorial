# 第 13 章 最初の契約と証明

> English version → [Chapter 13 A first contract and proof](../docs/13-first-contract.md)

ここから Rattle に戻ります。題材は [`rattle/tests/programs/separate/a`](https://github.com/anthropics/rattle/tree/main/rattle/tests/programs/separate/a) の `max` で、Rattle のリポジトリの CI で証明が通っているものです。自分のモジュール（第 1 章 1.4 の `myproj/`）に `mymax/` というパッケージを作って写経してください。元のクレート名は `a` ですが、中身が分かるようにここでは `mymax` とします。クレート名は BUILD のルール名 `mymax` になり、証明の中のモジュール名 `Rattle.mymax....` に現れます（元のリポジトリでは `Rattle.a....`）。

> **検証の状況**：13.8 を含むこの章の内容は、x86-64 Linux 上の Rattle コンパイラ（Rattle のリポジトリの 2026-12-17 の版、Bazel 9.3.1）で `myproj/mymax/` に置いて検査し、`bazel build //mymax` が exit 0 になること、13.7 の `.dev` の 2 つのコマンドが動くこと、やってみよう 1 が拒否され 2 が通ることを確認済みです。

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

（Rattle のリポジトリの中では `load("//bazel:rules.bzl", ...)` です。外のモジュールでは `@rattle//` を付けます。）

## 13.2 src/lib.rt：コードと契約

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

- `#[total]`：panic せず必ず止まる、という約束です。
- `ensures { ... }`：戻ったときに成り立つこと。中身は AnTT の命題で、`result` は戻り値、`x` と `y` は自然数として見えます。
- `specs.larger`：このクレートの `specs/Lib.antt` が公開している定義です。契約の中では Rattle の関数を呼べないので、言葉（仕様）は `specs/` に AnTT で書きます。

## 13.3 specs/Lib.antt：仕様

```antt
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

第 9 章で書いたものと同じです。`abbrev pub` なので、契約から参照でき、タクティクも中身を見通せます。

## 13.4 生成されるゴール

コンパイラは `max` を検査し、メモリ安全性などは自分で片づけたうえで、**証明すべきゴール** を残します。`max` に残るのは 1 つで、「戻り値が `ensures` を満たす」というゴール `returns` です。

ゴールは、関数ごとにレコード型 `needs.max-needs` としてまとめて生成されます。**関数を証明することは、このレコードの値を作ること** です。

## 13.5 proofs/Lib.antt：証明

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.mymax.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record { returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ] }
```

1 行ずつ読んでいきます。その前に、第 II 部で出てこなかった書き方を 3 つ説明します。

- `mod proofs ⦃this_target : ThisTarget⦄ where`：このファイルの残り全体を、`this_target` という引数を持つまとまり（セクション）にします。`⦃ ⦄` は「インスタンス引数」で、呼ぶ側が書かなくても自動で渡される引数です。中身を気にする必要はなく、**証明ファイルの決まり文句** として毎回この 2 行を写します。
- `{𝓁}`：第 7 章 7.8 のレベル引数です。受け取って `needs.max-needs {𝓁}` にそのまま渡すだけです。
- `record { returns = ... }`：第 9 章のレコードの値です。`needs.max-needs` は「ゴールの名前をフィールドに持つレコード型」なので、各フィールドに証明を入れます。


| 行 | 意味 |
|---|---|
| 最初の 2 行 | 決まり文句。契約は対象マシン（`ThisTarget`）を引数に取るので、証明ファイルはこの形で始める。`mod` の後の名前は、`Lib.antt` では `proofs` |
| `use Rattle.mymax.crate.needs as needs` | コンパイラが生成したゴールのモジュール。`mymax` はクレート名 |
| `pub max {𝓁} : needs.max-needs {𝓁}` | 関数 `max` のゴール一式への答え。名前を関数と同じにすると、答えとして認識される |
| `record { returns = ... }` | ゴール `returns` を埋める |
| `λ known. ...` | `known` には、その地点までに分かっている事実が詰まっている |
| `known.if-x-y.branch` | `if x < y` がどちらに進んだか。`inl`（then 側）か `inr`（else 側）の `⊎` |
| `elim ... [ inl way ↦ grind_qf \| inr way ↦ grind_qf ]` | 分岐ごとに `grind_qf` で閉じる。第 11 章 11.6 と同じ形 |

`known` の中の名前（`if-x-y` など）は、コンパイラが一定の規則で付けます。**名前は推測せず、出力からコピーしてください。** 規則は [`compiler/proving/derivation/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/derivation/README.md#what-a-goal-knows) にまとまっています。

| 段階 | `known` での名前 | 中のフィールド |
|---|---|---|
| 関数の入口 | `args`, `requires` | 各引数、各節 |
| 関数呼び出し | 関数名と、結果を受ける変数名: `isqrt-r` | `result`, `ensures` |
| 演算子 | 値を受ける変数名: `sum` | `result`, `is` |
| 判定 | `if-done`, `loop-i-test` | `is` |
| 合流した分岐 | `if-done` | 変化した場所、`branch` |
| ループ | `loop-i` | 変化した場所、`invariant` |
| `prove!` | `prove` | その主張 |

## 13.6 既定のタクティクに任せる

ゴールを一つずつ答える代わりに、`proofs/Lib.antt` に次の 1 行を書くと、答えていないゴールすべてに既定のタクティク（`grind_qf`、続いて `grind`）が試されます。

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

`max` 程度なら、これだけで証明が通ります。自分の補題を足したいときは、ルールセットにします。

```antt
pub ruleset default_tactic = (auto, my_lemma)
```

**実際の作業では、まず既定のタクティクを置き、残ったゴールだけに手で答えます。**

## 13.7 作業のループ

```sh
bazel run //mymax:mymax.dev                 # 変わった部分を検査し、残ったゴールを表示する
bazel run //mymax:mymax.dev -- --only max   # max だけ
bazel build //mymax                         # 仕上げ: exit 0 なら検証済み
```

`.dev` は、残った各ゴールについて、使える事実と、貼り付けて使える答えの雛形を表示します。証明の途中には `?` を書けます（AnTT と同じく、そこで何が要るかが表示されます）。出力が長いときは `grep -E '^error|^    goal'` で絞り込みます。

## やってみよう

1. `if x < y { y } else { x }` を `if x < y { x } else { y }` に変えて（最小値になる）、ビルドが **拒否される** ことを確かめましょう。証明が通ることと同じくらい、壊したら落ちることの確認が大切です。
2. `proofs/Lib.antt` の `max` を消して既定のタクティクの行だけにし、それでも通るか確かめましょう。
3. 同じクレートの `Tally`（13.8）も写経しましょう。

## 13.8 おまけ：モデルを持つ型

同じ `separate/a` には、契約の中で数として見える構造体 `Tally` もあります（詳しくは第 15 章）。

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

証明は 13.5 の `proofs/Lib.antt` に足します。ただし `from std.Path use refl` の行は、ファイルの末尾ではなく先頭の `from` 行の並び（`from std.Logic use inl, inr` の下）に置きます。AnTT では `from` 行はファイルの先頭、どの宣言よりも上に書く決まりで、末尾に足すと `a `from` line stands at the top of its file` というエラーになります。

メソッドの答えの名前は `impl-型名-メソッド名` です。
