# 第 14 章 ループと不変条件

> English version → [Chapter 14 Loops and invariants](../docs/14-loops.md)

ループを証明するには、**不変条件**（毎回の繰り返しの頭で成り立つ事実）を与えます。`#[total]` な関数の `while` / `loop` には、さらに **測度**（繰り返すたびに減る自然数）を与えます。どちらも `proofs/Invariants.antt` に書きます。

この章の例は [`rattle/docs/REFERENCE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md#a-loop) と [`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md#a-whole-crate) からとったものです。

## 14.1 写経：数え上げ（`for` ループ）

クレート名を `spikes` とします。`specs/Lib.antt`:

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

本体は、第 4 章 4.1 で普通の Rust として動かした `count_above` と同じです。違いは `#[total]` と `ensures` の 2 行だけです。`readings: &[u32]` は、契約の中では `readings.now : List ℕ` として見えます。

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

読み方は次のとおりです。

- 決まり文句の 2 行目は `mod invariants`。答えるべき型は `Rattle.CRATE.crate.given` の `関数名-given` です。
- ループの名前は、**`for` の変数**（ここでは `x`）か、**`while` の条件が最初に読む変数** から付きます。ここでは `loop-x` です。ラベル `'scan: while` を付けると `scan` になります。
- `now` は、ループの頭でのすべての変数です。`now.count` はカウンタ、`now.x-iterator` は **まだ処理していない残りのリスト**、`now.readings.now` は `&` の指す値です。
- 不変条件の前半「これまでの数 + 残りの数 = 全体の数」から、ループを抜けたとき（残りが空）に `ensures` が出ます。後半は `count += 1` がオーバーフローしないことに使います。

**スライスや `Vec` を `for` で回すループが最も証明しやすい形** です。仕様をリストの再帰で書いておけば、「処理済み + 残り = 全体」という不変条件がそのまま書けます。

`proofs/Lib.antt` には既定のタクティクの行だけを書きます。

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

これで各ゴールが既定のタクティクで証明されます。

## 14.3 ループが生むゴール

ループ 1 つにつき、次のようなゴールができます（`i` はループの名前）。

| ゴール | 中身 |
|---|---|
| `loop-i-init` | 入る前に不変条件が成り立つ |
| `loop-i-preserved` | 1 回まわった後も成り立つ |
| `loop-i-smaller` | 測度が減る（total の場合） |
| `overflow_add-count` など | 本体の演算 |
| `returns` | 抜けたときの不変条件と条件の否定から `ensures` が出る |

既定のタクティクを置かずに手で答えた例が、[`compiler/proving/proof-terms/tests/examples/scalars/ranges/proofs/Lib.antt`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/proof-terms/tests/examples/scalars/ranges/proofs/Lib.antt) にあります。

```antt
pub skip_to {𝓁} : skip_to-needs {𝓁}
skip_to = record {
  loop-cursor-init = λ _. tt;
  overflow_add-at = λ known. omega (known.loop-cursor-test.is, known.ranges.end);
  loop-cursor-preserved = λ _. tt;
  loop-cursor-smaller = λ known. omega known.loop-cursor-test.is;
}
```

`known.loop-cursor-test.is` は「ループの条件が真だった」という事実、`known.ranges.end` は「`end` は `u32` の範囲にある」という型からの事実です。

## 14.4 写経：線形探索（`while` と測度）

クレート名を `sift` とします。`src/lib.rt`:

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

- `#![targets("x86_64-linux")]` は、このクレートが対応するターゲットの宣言です（現在のターゲットはこれだけです）。この行がなくてもビルドはできますが、`usize` が 32 ビットの場合についてもゴールを証明しなければなりません。
- `ghost { from ... use ... };` で、契約の中で使う AnTT の名前を取り込みます。
- `ensures hit { ... }` のように、節には名前を付けられます。

`proofs/Invariants.antt`（`while` なので測度も要ります）:

```antt
abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
```

- 不変条件：「`i` より前には `key` はない」
- 測度：「残りの長さ」。測度の中では、`&` 変数は `.now` を付けずに `now.items` と書きます

`miss` 節は既定のタクティクでは閉じないので、手で答えます。

```antt
from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.sift.crate.needs use find-returns-clause-miss-goal

pub ruleset default_tactic = (auto, append-nil, append_assoc)

pub find-returns-clause-miss {𝓁} : find-returns-clause-miss-goal {𝓁}
find-returns-clause-miss known _ i found = grind (elements, known.loop-i.invariant i)
```

1 つのゴールだけに答えるときは `関数名-ゴール名` という名前で、型は `needs` の `関数名-ゴール名-goal` です。名前のない最初の節のゴールは `returns`、名前付きの節 `miss` のゴールは `returns-clause-miss` です。

（`known`、`_`、`i`、`found` の 4 引数は、ゴールが「`result ≡ None` ならば、すべての `i` について……」という形だからです。正確な引数と、取り込む名前の一覧は `.dev` の出力からコピーしてください。この節の完全な取り込み行は [SKILL.md](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md#a-whole-crate) にあります。）

## 14.5 不変条件の勘所

- **ループは不変条件に書いたことしか覚えていない。** `low ≤ high` のような範囲、変わらない長さ、変数どうしの関係も書く
- 不変条件が弱いと、`omega` / `grind` は「ありえない値」の反例を示す。強すぎると `preserved` が通らない
- タクティクは帰納法をしない。仕様の性質（第 12 章の `below-append` のような補題）は自分で証明し、`default_tactic` に足す
- 仕様が弱くても証明は通ってしまう。本体をわざと壊して、ビルドが落ちることを確かめる

## やってみよう

1. `count_above` の不変条件の後半を消すと、どのゴールが残るでしょう（`count += 1` のオーバーフロー）。
2. `find` の測度を消すと何と言われるか見てみましょう。
3. SKILL.md の `small`（`below` を使う例）も写経しましょう。第 12 章の `below-append` を `default_tactic` に足す必要があるかどうか試してください。
