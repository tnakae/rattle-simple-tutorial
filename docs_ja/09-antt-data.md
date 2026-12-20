# 第 9 章 データ型と関数

> English version → [Chapter 9 Data types and functions](../docs/09-antt-data.md)

この章のコードは [`antt/src/Basics.antt`](../antt/src/Basics.antt) にあり、検査済みです。`Lib.antt` に `pub mod Basics` を足し、上から順に打ち込みながら `antt check --allow-holes src/Basics.antt` を繰り返してください。

この章で学ぶことは次のとおりです。

- 関数の書き方（型シグネチャと節）と、`if` の代わりの `cond`
- 定義の **中身を見せるかどうか** を決める印 `unfoldable` と `abbrev`
- パターンマッチと再帰
- 自分の型を作る `data`（Rust の `enum`）と `record`（Rust の `struct`）
- `refl` と `antt nf` で、定義が正しく計算されるか確かめる方法

## 9.1 取り込み

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌
from native.Bool use ltb
from std.Bool use cond
from std.List use List, [], ◌∷◌
from std.Option use Option, none, some
from std.Path use refl, ◌≡◌
```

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

自然数には 2 種類あります。**`Prim.Native.Nat` のネイティブな `ℕ` を使ってください。** 大きな数も速く計算でき、`omega` と `grind` が扱えるのはこちらだけです（`std.Nat` の単項の `ℕ` と混ぜると型エラーになります）。Rattle の契約で `u32` などが表すのも、このネイティブな `ℕ` です。

使っていない名前を取り込むと、警告で教えてくれます。逆に取り込み忘れは、エラーの一文目が「どこから取り込めばよいか」を教えてくれます（第 8 章 8.4）。

## 9.2 関数と if

```antt
-- A function is a type signature and clauses
square : ℕ → ℕ
square n = n * n

-- cond instead of if
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

関数は 2 つの部分からできています（第 7 章 7.2）。

- **型シグネチャ** `square : ℕ → ℕ`：「`square` は `ℕ` を受け取って `ℕ` を返す」。引数が 2 つなら `ℕ → ℕ → ℕ` のように `→` を重ね、最後が戻り値の型です。
- **節**（clause）`square n = n * n`：左辺で引数に名前を付け、右辺に結果を書きます。Rust の `fn square(n: u64) -> u64 { n * n }` に当たります。`return` も `;` も要りません。

関数の適用に括弧は要りません。`larger x y` は Rust の `larger(x, y)` に当たります（第 7 章 7.3）。

Rust の `if x < y { y } else { x }` は、AnTT では `cond (ltb x y) y x` です。

- `ltb x y` は `x < y` を真偽値（`Bool`）として返します。
- `cond c a b` は「`c` が `true` なら `a`、そうでなければ `b`」です。`cond` も特別な構文ではなく、引数を 3 つ取るふつうの関数です。

> **`x < y` と `ltb x y` の違い**：AnTT では、`x < y` は **命題**（型。証明の対象）で、`ltb x y` は **計算できる真偽値**（`Bool`）です。`cond` に渡せるのは `Bool` だけなので、プログラムの中で比べるときは `ltb` を使います。Rattle の契約で `bool` の値を条件にするときに `b ≡ true` と書くのも、同じ理由です。

`larger` のシグネチャの先頭にある `abbrev pub` は、**ほかのモジュールに対して、この定義をどう見せるか** を決める印です。次の 9.3 で説明します。`larger` は第 13 章の Rattle の例（`separate/a` の `specs/Lib.antt`）と同じ定義です。

## 9.3 定義の中身は見えるか：`pub`・`unfolding`・`unfoldable`・`abbrev`

この節は、AnTT を書き始めた人が最もつまずくところです。少し長くなりますが、ここを押さえると以降の章のエラーがずっと読みやすくなります。

### 定義は「名前」と「中身」に分かれる

`square` という定義には、2 つのものがあります。

- **名前と型**：「`square` という、`ℕ → ℕ` の関数がある」
- **中身**（節）：「`square n` は `n * n` である」

Rust では、関数の中身はいつでも実行できます。AnTT では事情が違い、**定義の中身は、既定では誰にも見えません。同じファイルの中でもです。** 中身が見えない定義は、検査器にとって「中身の分からない箱」です。`square 7` は `square 7` のままで、`49` には計算されません。

第 8 章で `unfolding double` と書いたのはこのためでした。もう一度確かめましょう。この章の最後（9.8）にある `check-sum` から `unfolding sum` の行を消して検査すると、次のように拒否されます。

```
src/Basics.antt:74:13: TypeMismatch: in `check-sum`: write the line `unfolding sum` under the signature, as its one such line: a trial run with it got past this refusal
  `sum` does not unfold here: ...
  expected type `sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ []) ≡ 10`, but this has type `sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ []) ≡ sum (1 ∷ 2 ∷ 3 ∷ 4 ∷ [])`
```

`sum [ 1, 2, 3, 4 ]` が計算されないので、`10` と等しいことが分からない、というエラーです。

**展開する**（unfold）とは、「名前を中身に置き換えて計算を進める」ことです。`square 7` を展開すると `7 * 7`、さらに計算して `49` になります。

### なぜ既定で見えないのか

不便に見えますが、理由があります。

1. **中身を変えても、使う側が壊れにくい。** 使う側が「`sum` について証明済みの性質（補題）」だけを使っていれば、`sum` の書き方を変えても補題を直すだけで済みます。Rust で構造体のフィールドを非公開にして、メソッドだけを見せるのと同じ考え方です。
2. **検査が速い。** 中身を変えたとき、検査し直すのは「その中身を展開している宣言」だけです。また、2 つの式を比べるときに、見えない定義を際限なく展開せずに済みます。
3. **何に頼っているかが見える。** 証明の上の `unfolding sum` の行を見れば、その証明が `sum` の書き方そのものに頼っていることが分かります。

### 4 つの書き方

中身を見せる方法は、「名前を使えるか」（`pub`）と「中身を見られるか」の組み合わせで決まります。

| 書き方 | 他モジュールから名前を使える | 自分のモジュール（とその下）で中身を見る | 他モジュールで中身を見る |
|---|---|---|---|
| `f`（印なし） | いいえ | `unfolding f` と書いたときだけ | — |
| `pub f` | はい | `unfolding f` と書いたときだけ | できない（補題を通してだけ扱う） |
| `unfoldable pub f` | はい | `unfolding f` と書いたときだけ | `unfolding f` と書いたときだけ |
| `abbrev pub f` | はい | 常に（自動で展開される） | 常に（自動で展開される） |

- **`pub`**：Rust の `pub` と同じで、ほかのモジュールから名前を使えるようにします。中身は見せません。
- **`unfolding f`**：シグネチャの直下に書く行で、「この宣言の中では `f` を展開してよい」という意味です。`unfolding sum mirror` のように複数並べられます。効くのはその宣言の中だけです。
- **`unfoldable`**：`unfolding f` の行を書いてよい範囲を広げる印です。印がなければ、`unfolding f` を書けるのは `f` を宣言したモジュールと、その下のモジュールだけです。`unfoldable` を付けると、`f` の名前が使える所ならどこでも書けます。そのため `pub` と組にして `unfoldable pub` と書きます。
- **`abbrev`**（abbreviation、略記）：`unfolding` の行がなくても、**どこでも常に展開される** 定義にします。名前は「長い式に付けた略称」にすぎない、という意味です。Lean の `@[reducible] def` に当たります。

`abbrev` な定義を `unfolding` の行に書いても何も起きず、検査器が「この名前は消してよい」と注意してくれます。

```
note: `larger` is an `abbrev` with no `unfolding` line of its own, so it unfolds everywhere already: on this `unfolding` line the name does nothing and can go (in `check-larger`)
```

### 試してみる：印を変えると何が起きるか

この章の定義は、第 10〜12 章の `Proofs.antt`・`Tactics.antt`・`Specs.antt` から使われます。印を変えて `antt check src` を実行すると、違いがよく分かります（試したら元に戻してください）。

**`unfoldable pub sum` を `pub sum` に変える。** 第 10 章の `Proofs.antt` は、`unfolding sum` と書いて `sum` の性質を証明しています。`sum` が `unfoldable` でなくなると、ほかのモジュールからは展開できなくなります。

```
src/Proofs.antt:24:11: Scope: in `sum-append`: `sum` cannot be unfolded here: take it out of this `unfolding` and use a lemma about it; or, if you can change where it is declared, mark it `unfoldable` there, ...
```

「`unfolding` から外して補題を使うか、宣言した場所で `unfoldable` を付けよ」と言っています。

**`abbrev pub larger` を `pub larger` に変える。** すると、同じファイルの `check-larger`（9.8）が、`unfolding larger` を書けと言って拒否されます。さらに、第 11・12 章でタクティク `grind` を使う証明も失敗します。

```
src/Specs.antt:25:21: NoProofFound: in `larger-is-max`: ... `grind` found no proof.
  It did not look into `larger`, so these may not break the goal: the goal fails, where it asks for `a ≤ larger a b`, at `larger a b` = `0`, `a` = `1`
```

「`grind` は `larger` の中身を見なかった。だから `larger a b` が `0` で `a` が `1` という反例を否定できない」という意味です。**タクティクも、見えない定義の中身は使えません。** `larger` を `unfoldable pub` にして、各証明に `unfolding larger` を足せば通りますが、使う所すべてに行を足すことになります。

### どれを選ぶか

- **迷ったら印なし**（または `pub`）。中身に頼る証明は、同じモジュールの中で `unfolding` を付けて書き、外には補題を見せます。
- **ほかのモジュールで、計算や帰納法の証明に中身を使いたい** なら `unfoldable pub`。この章の `sum`・`size`・`mirror` は、第 10 章で別モジュールから証明するので `unfoldable pub` にしています。
- **短い式に名前を付けただけで、いつも中身を見てほしい** なら `abbrev pub`。`larger` のような小さな関数や、`IsEven n = ...` のような「命題を返す関数」（第 12 章）がこれに当たります。

**Rattle の `specs/` に書く定義は、原則として `abbrev pub`** にします。Rattle が契約から作るゴールの中で、タクティクが `larger` などの中身をそのまま見通せるからです（第 13 章）。

> **`antt nf` は中身を見る**：`antt nf src/Basics.antt NAME` は、印に関係なく定義をすべて展開して計算します（「この値は何になるか」を見る道具だからです）。`unfolding` の行が要るのは、検査（`antt check`）のときです。

## 9.4 パターンマッチと再帰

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

AnTT では `match` を書かず、**場合ごとに節を 1 行ずつ** 並べます。左辺の `[]` や `(x ∷ rest)` がパターンで、上から順に照合されます。パターンの中の変数（`x`、`rest`）には、照合された部分が入ります。コンストラクタに引数があるパターンは `(x ∷ rest)`、`(suc n)` のように括弧で囲みます。

### 自然数とリストの「形」

パターンに書けるのは、その型の値の **形**（コンストラクタ。9.5）です。

- 自然数は、`zero`（0）と `suc n`（`n` の次の数、つまり `n + 1`）の 2 つの形を持つ型として扱えます。`3` は `suc (suc (suc zero))` です。`pred (suc n) = n` は「`n + 1` の 1 つ前は `n`」で、`pred 5` は `4` になります。パターンに `0` や `n + 1` は書けず、`zero` と `suc n` と書きます（右辺では `0` や `n + 1` と書けます）。
- リストは `[]`（空）と `x ∷ rest`（先頭 `x` と、残りのリスト `rest`）の 2 つの形です。`∷` は右に結合するので、`1 ∷ 2 ∷ []` は `1 ∷ (2 ∷ [])` です。リテラルは `[ 1, 2, 3 ]` のように、括弧の内側にも空白を入れます。
- 使わない部分は `_` で受けられます（9.6 の `head (x ∷ _)`）。

### 計算を追う

`sum [ 1, 2, 3 ]` が計算される様子を追ってみましょう。`[ 1, 2, 3 ]` は `1 ∷ 2 ∷ 3 ∷ []` の略記です。

```
sum (1 ∷ 2 ∷ 3 ∷ [])
= 1 + sum (2 ∷ 3 ∷ [])        -- 2 番目の節 (x = 1, rest = 2 ∷ 3 ∷ [])
= 1 + (2 + sum (3 ∷ []))
= 1 + (2 + (3 + sum []))
= 1 + (2 + (3 + 0))           -- 1 番目の節
= 6
```

各段は「左辺のパターンに当てはまる節を探し、右辺に置き換える」の繰り返しです。9.3 の「展開する」とは、まさにこの置き換えのことです。

### すべての場合を書く

Rust の `match` と同じく、**すべての形を節で覆う** 必要があります。たとえば `pred zero = zero` の節を消すと、`MissingCases` で拒否され、足すべき節がエラーに書かれます。

```
MissingCases: no clause covers the case `pred zero`, ...; write the clause `pred zero = …` (in `pred`)
```

（AnTT には「失敗する」関数がないので、Rust の `panic!` のように途中で投げ出すことはできません。）

### 再帰は構造的再帰だけ

再帰は **構造的再帰** に限られます。**引数のパターンから取り出した一部分に対してだけ**、自分を呼べます。`sum (x ∷ rest)` の中で `sum rest` を呼ぶのは、`rest` が `x ∷ rest` の一部分なので許されます。

こう制限するのは、**必ず止まる** ことを保証するためです。呼ぶたびに引数が小さくなるので、いつか `[]` や `zero` に達します。止まらない関数を許すと、`loop n = loop n` のような「何でも証明できてしまう」定義が書けてしまいます。実際、これは `NotStructural` で拒否されます。

```
NotStructural: in `loop`: write the pattern's own variable at the argument that gets smaller; ...
```

引数が素直に小さくならない計算（二分探索など）は、「燃料」と呼ぶ回数の引数を足して、燃料のほうを構造的に減らします（第 17 章の `climb`）。

## 9.5 data で型を作る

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

各形（Rust のバリアント）を **コンストラクタ** と呼び、その型を「引数の型 → 作る型」の形で書きます。コンストラクタは関数のように使えますが、中身（節）はありません。`circle 2` はそれ以上計算されない値で、パターンマッチで取り出すためのものです。9.4 の `zero`・`suc`・`[]`・`∷` も、すべてコンストラクタです。

`area3` は円の面積を π ≒ 3 で近似したもので、`area3 (circle 2)` は `12`、`area3 (rect 3 4)` は `12` です。

`Type 0` は「普通の型」の集まりです（第 7 章 7.8。Lean の `Type`、Agda の `Set` に当たります）。`ℕ` も `Shape` も `Type 0` に属します。命題も型なので、命題の型もふつうは `Type 0` です。

### 型引数を取る型

Rust の `enum Tree<A>` のように、型を引数に取る型も作れます。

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

```rust
enum Tree<A> {
    Leaf,
    Node(Box<Tree<A>>, A, Box<Tree<A>>),
}
```

- `Tree` は二分木です。`leaf` は空の木、`node l x r` は左の部分木 `l`、値 `x`、右の部分木 `r` からなる節点です。
- `(A : Type ℓ)` が型引数で、Rust の `<A>` に当たります。`Tree ℕ` は自然数の木、`Tree Bool` は真偽値の木です。
- `size` は節点の数を数え、`mirror` は左右を入れ替えます。どちらも部分木 `l`・`r` に対してだけ再帰しているので、構造的再帰です。

**`{ℓ}` は宇宙レベルの引数** で、名前の直後に書きます。`Type 0` に属する型（`ℕ` など）の木だけでなく、`Type 0` そのものを要素に持つ `Type 1` などの木も作れるように、レベルを引数にしています。ふつうは推論されるので、使う側が意識することはほとんどありません。最初は「型引数を取る定義には `{ℓ}` を付け、`Type ℓ` と書く」と覚えておけば十分です。

**`{A : Type ℓ}` は暗黙の引数** です。波括弧の引数は、呼び出し側が書かなくても、ほかの引数から推論されます。`size t` と書けば、`t : Tree ℕ` から `A = ℕ` と分かります。Rust のジェネリック関数 `fn size<A>(t: &Tree<A>)` で `size(&t)` と呼べるのと同じです。

推論できないときは、Rust の `size::<u64>(...)` のように明示します。たとえば `size (node leaf 1 leaf)` では、`1` が何の型の数なのか決まらず、`CannotInfer` で拒否されます。

```
CannotInfer: in `t4`: give it as `size {A = …}`, or put the numeral under a typed `let`
  the numeral `1` takes its meaning from the type expected here, which is not yet determined
```

`size {A = ℕ} (node leaf 1 leaf)` と書けば通ります。

## 9.6 Option と elim

```antt
head : List ℕ → Option ℕ
head [] = none
head (x ∷ _) = some x

or_zero : Option ℕ → ℕ
or_zero o = elim o [ none ↦ 0 | some v ↦ v ]
```

`Option` は Rust の `Option` と同じで、「値がないかもしれない」ことを表す型です。`none` が Rust の `None`、`some x` が `Some(x)` です。`head` はリストの先頭を返しますが、空リストには先頭がないので `none` を返します。Rust の `list.first()` に当たります。

`or_zero` は、`none` なら `0`、`some v` なら `v` を返します。Rust の `o.unwrap_or(0)` です。ここでは節ではなく、**式としての場合分け** `elim` を使っています。

```
elim o [ none ↦ 0 | some v ↦ v ]
     ^   ^^^^^^^^   ^^^^^^^^^^
     |   1 つ目の場合 2 つ目の場合
     場合分けする値
```

| Rust | AnTT |
|---|---|
| `match o { None => 0, Some(v) => v }` | `elim o [ none ↦ 0 \| some v ↦ v ]` |
| `=>` | `↦` |
| `,`（腕の区切り） | `\|` |

節で書くと `or_zero none = 0` と `or_zero (some v) = v` の 2 行になり、意味は同じです。節は関数の引数で場合分けするとき、`elim` は式の途中で場合分けしたいときに使います。第 13 章では、Rattle が渡す「`if` がどちらに進んだか」を `elim known.if-x-y.branch [ inl way ↦ ... | inr way ↦ ... ]` で場合分けします。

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

`record` は Rust の `struct` に当たります。`data` が「いくつかの形のどれか 1 つ」（Rust の `enum`）なのに対して、`record` は「すべてのフィールドを同時に持つ」型です。

| Rust | AnTT |
|---|---|
| `struct Point { x: u64, y: u64 }` | `record Point : Type 0 where` に続けて、字下げした行に `x : ℕ` |
| `Point { x: 0, y: 0 }` | `record { x = 0; y = 0 }`（区切りは `;`） |
| `p.x` | `p.x` |
| `Point { x: p.x + 1, ..p }` | `record p { x = p.x + 1 }` |

`record p { x = ... }` は「`p` をもとに、`x` だけ変えた新しい値」です。AnTT の値は変更できないので、`p` そのものは変わりません。`shift origin` の `x` は `1`、`y` は `0` です。

レコードは第 13 章以降で重要になります。Rattle は、関数の契約から「証明すべきゴールを並べたレコード型」を作り、証明はその各フィールドを埋めた `record { ... }` として書くからです。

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

`check-square : square 7 ≡ 49` は「`square 7` と `49` は等しい」という命題で、`refl` はその証明です。`refl` は「**両辺を計算すると同じ値になる**」ことを表します（第 10 章で詳しく扱います）。Rust のテストの `assert_eq!(square(7), 49)` に近いものですが、実行時ではなく検査のときに確かめられます。

9.3 で見たとおり、計算するには定義の中身が見えていなければなりません。

- `square` と `sum` は印が `abbrev` ではないので、`unfolding` の行が要ります（同じモジュールなので、`unfoldable` かどうかは関係ありません）。
- `larger` は `abbrev` なので、`unfolding` の行が要りません。

値を見るだけなら、`antt nf` を使う方法もあります（第 8 章 8.3）。`antt nf` が計算するのは引数のない定義なので、値に名前を付けてから実行します。

```antt
total : ℕ
total = sum [ 5, 6, 7 ]
```

```sh
antt nf src/Basics.antt total   # → 18
```

`antt nf` は「値を見る」道具、`refl` による証明は「値が正しいことを検査に残す」道具です。一度確かめた計算を、後で定義を変えたときにも自動で確かめ直したいなら、`check-sum` のように証明として書いておきます。

## まとめ

- 関数は「型シグネチャ」と「節」で書く。`if` の代わりに `cond`、比較は `ltb` などの `Bool` を返す関数
- 定義の中身は既定で見えない。中身を使う宣言には `unfolding f` を書く
- `pub` は名前を見せ、`unfoldable` は他モジュールにも `unfolding` を許し、`abbrev` はどこでも自動で展開させる。Rattle の `specs/` は `abbrev pub`
- `match` の代わりに、場合ごとの節か `elim`。すべての場合を覆い、再帰は構造的再帰だけ
- `data` は Rust の `enum`、`record` は Rust の `struct`

## やってみよう

1. `check-sum` の `unfolding sum` を消すとどうなるか確かめましょう。
2. `unfoldable pub sum` を `pub sum` に変えて `antt check src` を実行し、どのファイルのどの証明が拒否されるか確かめましょう（確かめたら元に戻します）。
3. `Shape` に `triangle : ℕ → ℕ → Shape` を足すと、`area3` が `MissingCases` で拒否されます。エラーが示す節を貼り付けて直してください。
4. `total : ℕ` と `total = sum [ 5, 6, 7 ]` を足し、`antt nf src/Basics.antt total` で計算してみましょう。`size {A = ℕ} (node leaf 1 leaf)` でも試してみましょう。
