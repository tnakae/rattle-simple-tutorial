# 第 12 章 仕様を書く

> English version → [Chapter 12 Writing specifications](../docs/12-antt-specs.md)

Rattle の `specs/` に書くのは、契約が使う **定義** です。この章では、仕様を書くときに使う形を AnTT だけで練習します。コードは [`antt/src/Specs.antt`](../antt/src/Specs.antt) にあります（検査済み）。

```antt
from Prim.Native.Nat use ℕ, ◌+◌, ◌≤◌
from native.Bool use ltb
from native.List use get_elem?
from std.Bool use cond
from std.List use List, [], ◌++◌, ◌∷◌, append_assoc
from std.Logic use ◌≢◌, ◌⊎◌
from std.Option use some
from std.Path use refl, ◌≡◌
from tutorial.Basics use larger
```

## 12.1 述語は「型を返す関数」

```antt
abbrev pub IsEven : ℕ → Type 0
IsEven n = (k : ℕ) × (n ≡ k + k)

six-is-even : IsEven 6
six-is-even = (3, refl)
```

`IsEven n` は「`n` は偶数」という命題です。型が `Type 0` で終わる関数が、述語です。`(k : ℕ) × (n ≡ k + k)` は「ある `k` があって `n ≡ k + k`」という存在命題で、その証明は **証拠の組**（`k` と、等式の証明）です。

`×` は平らで、`A × B × C` は 3 つ組です。成分は `.0`、`.1`、`.2` で取り出します。

## 12.2 関数としての仕様と、関係としての仕様

仕様の書き方は 2 通りあります。

**関数として**：答えを計算する関数を書き、実装の結果がそれに等しいことを求めます。

```antt
abbrev pub larger : ℕ → ℕ → ℕ      -- 第 9 章
larger x y = cond (ltb x y) y x
-- 契約: ensures { result ≡ specs.larger x y }
```

**関係として**：「どの答えなら許されるか」だけを書きます。

```antt
abbrev pub IsMax : ℕ → ℕ → ℕ → Type 0
IsMax a b m = (a ≤ m) × (b ≤ m) × ((m ≡ a) ⊎ (m ≡ b))
-- 契約: ensures { specs.IsMax x y result }
```

関係で書くと、**どう計算するかを実装に任せられます。** 第 16 章の ray_tracer の仕様は、この考え方を突き詰めたものです（交点の求め方も丸め方も、許される範囲を決めるだけで、計算方法は決めない）。

## 12.3 アルゴリズムが仕様を満たすことの証明

```antt
larger-is-max : (a b : ℕ) → IsMax a b (larger a b)
larger-is-max a b = grind
```

これは「関数として書いた `larger`（アルゴリズム）が、関係として書いた `IsMax`（仕様）を満たす」という定理です。

## 12.4 仕様が答えを一つに決めること

```antt
max-unique : (a b m n : ℕ) → IsMax a b m → IsMax a b n → m ≡ n
max-unique a b m n p q = grind
```

関係として書いた仕様が **答えを一意に決める** なら、仕様を満たす実装はどれも同じ値を返します。12.3 と合わせると、「`IsMax` を満たすどんな実装も、`larger` と同じ値を返す」と言えます。これが第 17 章の骨組みです。

## 12.5 全称と否定

```antt
abbrev pub Absent : ℕ → List ℕ → Type 0
Absent key xs = (i : ℕ) → get_elem? xs i ≢ some key
```

「どの添字 `i` についても、`xs` の `i` 番目は `key` でない」という命題です。`get_elem? xs i` は `Option` を返す添字アクセスで、Rattle の `xs[i]` は契約の中でこの形になります。

## 12.6 再帰的な仕様と、その補題

```antt
abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest

pub below-append : (limit : ℕ) (xs ys : List ℕ) → below limit (xs ++ ys) ≡ below limit xs ++ below limit ys
below-append _ [] _ = refl
below-append limit (x ∷ xs) ys = grind (append_assoc, below-append limit xs ys)
```

`below limit xs` は、`xs` のうち `limit` 未満の要素を順に並べたリストです。Rattle で `for` ループの結果を述べるには、このように **リストの構造に沿って再帰する仕様** がいちばん扱いやすい形です（第 14 章）。

タクティクは帰納法をしないので、仕様の性質（ここでは `++` との分配）は、帰納法の補題として自分で証明しておきます。第 14 章では、この補題を Rattle の既定のタクティクに足します。

## 仕様を書くときの決まり

- `specs/` の定義は `abbrev pub` にする（契約から名前で呼べ、タクティクが中身を見通せる）
- 述語の型は `Type 0` で終わらせる
- `bool` を返す関数を命題として使うときは `≡ true` を付ける
- 仕様が弱すぎても証明は通ってしまう。結果と新しい状態のすべての場合を覆っているかを確かめる

## やってみよう

1. `IsMax` の `((m ≡ a) ⊎ (m ≡ b))` を消すと、`max-unique` は証明できなくなります。`grind` がどんな反例を示すか見てみましょう。仕様が答えを決めきれていないことが分かります。
2. `IsEven 7` を証明しようとして、なぜできないかを考えましょう。
