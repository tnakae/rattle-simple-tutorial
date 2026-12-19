# 第 9 章 データ型と関数

> English version → [Chapter 9 Data types and functions](../docs/09-antt-data.md)

この章のコードは [`antt/src/Basics.antt`](../antt/src/Basics.antt) にあり、検査済みです。`Lib.antt` に `pub mod Basics` を足し、上から順に打ち込みながら `antt check --allow-holes src/Basics.antt` を繰り返してください。

## 9.1 取り込み

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌
from native.Bool use ltb
from std.Bool use cond
from std.List use List, [], ◌∷◌
from std.Option use Option, none, some
from std.Path use refl, ◌≡◌
```

自然数には 2 種類あります。**`Prim.Native.Nat` のネイティブな `ℕ` を使ってください。** 大きな数も速く計算でき、`omega` と `grind` が扱えるのはこちらだけです（`std.Nat` の単項の `ℕ` と混ぜると型エラーになります）。Rattle の契約で `u32` などが表すのも、このネイティブな `ℕ` です。

使っていない名前を取り込むと、警告で教えてくれます。

各行が何を取り込んでいるかは次のとおりです。**AnTT のファイルは何も自動では取り込まない** ので、`ℕ` や `+` まで自分で `use` します（Rust の prelude のようなものはない）。

| 取り込み元 | 取り込むもの |
|---|---|
| `Prim.Native.Nat` | 自然数の型 `ℕ`、その作り方 `zero` と `suc`、演算子 `◌+◌` `◌*◌` |
| `native.Bool` | 自然数の比較を `Bool` で返す関数 `ltb`（less than）、`leb`、`eqb` |
| `std.Bool` | `Bool`、`true`、`false`、if の代わりの `cond` |
| `std.List` | リストの型 `List`、空リスト `[]`、先頭に付ける `◌∷◌` |
| `std.Option` | `Option`、`none`、`some`（Rust の `Option` と同じもの。名前は小文字） |
| `std.Path` | 等式 `◌≡◌` と、その証明 `refl` |

演算子は `◌+◌` という名前で取り込みます。`◌` は「ここに引数が入る」という印で、使うときは `a + b` と書きます。

## 9.2 関数と if

```antt
-- A function is a type signature and clauses
square : ℕ → ℕ
square n = n * n

-- cond instead of if
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

関数の適用に括弧は要りません。`larger x y` は Rust の `larger(x, y)` に当たります（第 7 章 7.3）。Rust の `if x < y { y } else { x }` は、AnTT では `cond (ltb x y) y x` です。`cond c a b` は「`c` が `true` なら `a`、そうでなければ `b`」、`ltb x y` は `x < y` を真偽値（`Bool`）として返します。

> **`x < y` と `ltb x y` の違い**：AnTT では、`x < y` は **命題**（型。証明の対象）で、`ltb x y` は **計算できる真偽値**（`Bool`）です。`cond` に渡せるのは `Bool` だけなので、プログラムの中で比べるときは `ltb` を使います。Rattle の契約で `bool` の値を条件にするときに `b ≡ true` と書くのも、同じ理由です。

`larger` は第 13 章の Rattle の例（`separate/a` の `specs/Lib.antt`）と同じ定義です。

## 9.3 パターンマッチと再帰

```antt
pred : ℕ → ℕ
pred zero = zero
pred (suc n) = n

unfoldable pub sum : List ℕ → ℕ
sum [] = 0
sum (x ∷ rest) = x + sum rest
```

Rust の `match` と並べると、次のようになります。

```rust
fn sum(list: &[u64]) -> u64 {
    match list {
        [] => 0,
        [x, rest @ ..] => x + sum(rest),
    }
}
```

AnTT では `match` を書かず、**場合ごとに節を 1 行ずつ** 並べます。左辺の `[]` や `(x ∷ rest)` がパターンで、上から順に照合されます。

`sum [ 1, 2, 3 ]` が計算される様子を追ってみましょう。`[ 1, 2, 3 ]` は `1 ∷ 2 ∷ 3 ∷ []` の略記です。

```
sum (1 ∷ 2 ∷ 3 ∷ [])
= 1 + sum (2 ∷ 3 ∷ [])        -- 2 番目の節 (x = 1, rest = 2 ∷ 3 ∷ [])
= 1 + (2 + sum (3 ∷ []))
= 1 + (2 + (3 + sum []))
= 1 + (2 + (3 + 0))           -- 1 番目の節
= 6
```

- 自然数も、`zero`（0）と `suc n`（`n` の次の数、つまり `n + 1`）の 2 つの形を持つ型として扱えます。`pred (suc n) = n` は「`n + 1` の 1 つ前は `n`」です。パターンに `0` や `n + 1` は書けず、`zero` と `suc n` と書きます。
- リストは `[]`（空）と `x ∷ rest`（先頭と残り）です。リテラルは `[ 1, 2, 3 ]` のように、括弧の内側にも空白を入れます。
- 再帰は **構造的再帰** に限られます。引数の一部分に対してだけ自分を呼べます（`sum rest`）。

## 9.4 data で型を作る

```antt
data Shape : Type 0 where
  circle : ℕ → Shape
  rect : ℕ → ℕ → Shape

area3 : Shape → ℕ
area3 (circle r) = 3 * r * r
area3 (rect w h) = w * h
```

Rust の `enum` と同じものです。

```rust
enum Shape {
    Circle(u64),
    Rect(u64, u64),
}
```

| Rust | AnTT |
|---|---|
| `enum Shape { ... }` | `data Shape : Type 0 where` に続けて、字下げした行に各形を書く |
| `Circle(u64)` | `circle : ℕ → Shape`（「`ℕ` を 1 つ受け取って `Shape` を作る」） |
| `Rect(u64, u64)` | `rect : ℕ → ℕ → Shape` |
| `Shape::Circle(2)` | `circle 2` |
| `match s { Shape::Circle(r) => ..., ... }` | 節 `area3 (circle r) = ...` |

各形（Rust のバリアント）を **コンストラクタ** と呼び、その型を「引数の型 → 作る型」の形で書きます。

`Type 0` は「普通の型」の集まりです（第 7 章 7.8。Lean の `Type`、Agda の `Set` に当たります）。命題も型なので、命題の型もふつうは `Type 0` です。

型引数を取る型も作れます。`{ℓ}` は宇宙レベルの引数で、名前の直後に書きます。

```antt
pub data Tree {ℓ} (A : Type ℓ) : Type ℓ where
  leaf : Tree A
  node : Tree A → A → Tree A → Tree A

unfoldable pub size {ℓ} : {A : Type ℓ} → Tree A → ℕ
size leaf = 0
size (node l x r) = suc (size l + size r)

unfoldable pub mirror {ℓ} : {A : Type ℓ} → Tree A → Tree A
mirror leaf = leaf
mirror (node l x r) = node (mirror r) x (mirror l)
```

`{A : Type ℓ}` は暗黙の引数で、呼び出し側が書かなくても推論されます。

## 9.5 公開と展開：`pub`・`unfoldable pub`・`abbrev pub`

ほかのモジュールから名前を使うには `pub` が要ります。さらに、**中身まで見せるか** を選びます。

| 書き方 | 他モジュールから名前を使える | 他モジュールで展開できる |
|---|---|---|
| （なし） | いいえ | いいえ |
| `pub f` | はい | いいえ（補題を通してだけ扱う） |
| `unfoldable pub f` | はい | `unfolding f` と書いたときだけ |
| `abbrev pub f` | はい | 常に（自動で展開される） |

第 10 章で `sum` や `mirror` について別モジュールから証明するので、ここでは `unfoldable pub` にしています。**Rattle の `specs/` に書く定義は、原則として `abbrev pub`** にします。契約が名前で参照でき、タクティクが中身を見通せるからです（第 13 章）。

## 9.6 Option と elim

```antt
head : List ℕ → Option ℕ
head [] = none
head (x ∷ _) = some x

or_zero : Option ℕ → ℕ
or_zero o = elim o [ none ↦ 0 | some v ↦ v ]
```

`elim e [ p ↦ a | q ↦ b ]` は Rust の `match` に当たる式です。

## 9.7 record

```antt
record Point : Type 0 where
  x : ℕ
  y : ℕ

origin : Point
origin = record { x = 0; y = 0 }

shift : Point → Point
shift p = record p { x = p.x + 1 }
```

`record p { x = ... }` は Rust の `Point { x: ..., ..p }` です。後で見るとおり、Rattle の証明は「ゴールを並べたレコードを埋める」形で書きます。

## 9.8 計算で確かめる

```antt
check-square : square 7 ≡ 49
unfolding square
check-square = refl

check-sum : sum [ 1, 2, 3, 4 ] ≡ 10
unfolding sum
check-sum = refl

check-larger : larger 3 8 ≡ 8
check-larger = refl
```

`larger` は `abbrev` なので、`unfolding` の行が要りません。

## やってみよう

1. `check-sum` の `unfolding sum` を消すとどうなるか確かめましょう。
2. `Shape` に `triangle : ℕ → ℕ → Shape` を足すと、`area3` が `MissingCases` で拒否されます。エラーが示す節を貼り付けて直してください。
3. `antt nf src/Basics.antt` で何かを計算できるように、`total : ℕ` と `total = sum [ 5, 6, 7 ]` を足して実行してみましょう。
