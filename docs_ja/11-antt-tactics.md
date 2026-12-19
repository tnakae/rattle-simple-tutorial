# 第 11 章 タクティク

> English version → [Chapter 11 Tactics](../docs/11-antt-tactics.md)

AnTT のタクティクは、証明が来るべき場所に置く **項** です。`by` はありません。この章のコードは [`antt/src/Tactics.antt`](../antt/src/Tactics.antt) にあります（検査済み）。

```antt
from Prim.Native.Nat use ℕ, ◌*◌, ◌+◌, ◌-◌, ◌<◌, ◌≤◌
from std.List use List, [], ◌++◌, ◌∷◌
from std.Logic use inl, inr, ◌⊎◌
from std.Path use ◌≡◌
from tutorial.Basics use larger, sum
```

## 11.1 どれを使うか

| ゴール | 使うタクティク |
|---|---|
| 自然数の線形な等式・不等式 | `omega` |
| 数・等式・関数・場合分けが混ざったもの | `grind` |
| `Bool` や `Option` で分岐するコードについての等式 | `grind_qf` |
| 仮定が矛盾している | `absurd omega` |
| 等式で書き換える | `rw L t`, `simp L t` |

タクティクはどれも `(補題, h x)` のようなリストを受け取ります。`omega`・`grind`・`grind_qf` は、文脈にある仮定も自分で読みます。

**証明を手で書く前に、まず `omega`、次に `grind` を試してください。** Rattle の既定のタクティクも、中身は `grind_qf` と `grind` です。

## 11.2 omega：線形算術

```antt
lt-trans : (a b c : ℕ) → a < b → b < c → a + 2 ≤ c
lt-trans a b c p q = omega

monus : (a b : ℕ) → b ≤ a → a - b + b ≡ a
monus a b h = omega
```

文脈の `p`、`q`、`h` は、何も書かなくても `omega` が読みます。自然数の引き算は 0 で止まる（`2 - 5 ≡ 0`）ので、`monus` には `b ≤ a` が必要です。

証明できないときは、**ゴールを破る値** を示してくれます。

```antt
bad : (a b : ℕ) → a < b + 1 → a < b
bad a b h = omega
```

```
TacticRefused: in `bad`: `omega`: the goal does not follow from what it read.
All of that holds, and the goal fails, at `a` = 0, `b` = 0. ...
```

実際に `a = b = 0` は反例です。示された値が本物の反例なら主張が誤っていますし、ありえない値なら、何かの事実を渡し忘れています。この読み方は、Rattle で不変条件を直すときにそのまま使えます。

## 11.3 帰納法の仮定を渡す

第 10 章の `sum-append` は、`omega` を使うと次のように短くなります。

```antt
sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
sum-append [] ys = omega
sum-append (x ∷ xs) ys = omega (sum-append xs ys)
```

## 11.4 omega は積を展開する

```antt
square-step : (r : ℕ) → (r + 1) * (r + 1) ≡ r * r + 2 * r + 1
square-step r = omega
```

`omega` は積を展開してから、`r * r` のような非線形の項を 1 つの未知数として扱います。この性質は第 17 章の整数平方根で効いてきます。ただし、`a ≤ b → a * a ≤ b * b` のような非線形の推論は自分ではできないので、補題にして渡します。

## 11.5 grind と grind_qf

```antt
larger-is-upper : (a b : ℕ) → (a ≤ larger a b) × (b ≤ larger a b)
larger-is-upper a b = grind

larger-comm : (a b : ℕ) → larger a b ≡ larger b a
larger-comm a b = grind_qf
```

`larger` は `cond (ltb x y) y x` でした。`grind` は `ltb a b` が `true` か `false` かで場合分けし、算術と組み合わせます。`×`（かつ）のゴールもまとめて扱えます。

## 11.6 ⊎ を作る・使う

```antt
compare : (a b : ℕ) → (a < b) ⊎ (b ≤ a)
compare a b = omega

use-compare : (a b : ℕ) → (a < b) ⊎ (b ≤ a) → a ≤ larger a b
use-compare a b h = elim h [ inl lt ↦ grind | inr ge ↦ grind ]
```

`⊎` の値は `inl`（左）か `inr`（右）です。`elim h [ inl lt ↦ ... | inr ge ↦ ... ]` で場合分けし、各場合の証拠に `lt`、`ge` と名前を付けます。この書き方は、Rattle で `if` の分岐ごとに証明するときにそのまま出てきます（第 13 章）。

数について場合分けしたいときは、場合分けそのものを `omega` に作らせるのが定石です。

```antt
let cases : (i < k) ⊎ (k ≤ i) = omega in elim cases [ inl lt ↦ ... | inr ge ↦ ... ]
```

## 11.7 矛盾から何でも

```antt
impossible : (n : ℕ) → n < n → n ≡ 42
impossible n h = absurd omega
```

`absurd` は `⊥`（偽）の証明を受け取って、どんなゴールでも閉じます。`omega` は矛盾した仮定から `⊥` を導けます。

## やってみよう

1. `monus` から仮定 `b ≤ a` を外して、`omega` が示す反例を読みましょう。
2. `square-step` を `(r + 2) * (r + 2) ≡ r * r + 4 * r + 4` に変えても通るか確かめましょう。
