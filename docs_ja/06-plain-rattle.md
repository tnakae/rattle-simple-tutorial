# 第 6 章 Rust と Rattle の違い

> English version → [Chapter 6 How Rattle differs from Rust](../docs/06-plain-rattle.md)

第 2〜4 章で学んだ Rust の文法は、Rattle でもそのまま使えます。この章では、**何が同じで、何が増え、何が変わるのか** を一か所にまとめます。迷ったら、この章の表に戻ってきてください。

## 6.0 3 つの書き方

Rattle のコードには 2 つの書き方（方言）があります。普通の Rust と並べると、次のようになります。

| | Rust | Rattle の Rust 方言（第 5 章） | 素の Rattle（この章から） |
|---|---|---|---|
| 書き方 | `.rs` | `#![dialect(Rust)]` を付けた `.rt`、または `.rs` | 何も付けない `.rt` |
| 文法 | — | Rust とほぼ同じ | Rust の文法 ＋ 契約などの追加の構文（6.1） |
| オーバーフロー・範囲外の添字 | 実行時に panic（またはラップ） | 実行時に panic | **起きないことを証明する**（6.2） |
| 自分で定義した型を捨てる | 自由 | 自由 | `#[derive(Drop)]` が要る（6.3） |
| `println!` などの入出力 | 自由 | 自由（`main` は既定で `#[unconfined]`） | `#[unconfined]` を付けた関数だけ（6.4） |
| 何が保証されるか | 型安全・メモリ安全（`unsafe` の外） | 未定義動作がないこと（`unsafe` の中も含めて証明） | 未定義動作がないことに加えて、**契約に書いたこと** |
| panic | 巻き戻す（unwind） | 巻き戻さず即終了（`SIGILL`） | 同左。`#[total]` なら起きないことを証明する |

2 つの方言は互いに呼び出せます。既存の Rust コードを方言で動かしておき、証明したい部分だけを素の Rattle に移す、という進め方ができます。

## 6.1 Rattle で増える構文

素の Rattle で Rust に **加わる** 構文は、次のものがほぼすべてです。中括弧 `{ ... }` の中身は Rust ではなく **AnTT の式**（第 7 章から学ぶ）で、実行されることはありません。

| 構文 | 例 | 意味 | 詳しくは |
|---|---|---|---|
| `requires { P }` | `requires { length all.now ≡ 4 }` | 前提条件。呼ぶ側が `P` を証明する | 6.2 |
| `ensures { Q }`, `ensures 名前 { Q }` | `ensures { result ≡ specs.larger x y }` | 事後条件。戻ったら `Q` が成り立つ | 第 13 章 |
| `#[total]`, `#[never_panics]`, `#[unconfined]` | `#[total] pub fn max(...)` | 関数の性質の約束 | 6.4 |
| `#![total]` | ファイルの先頭 | クレート全体の既定 | 6.4 |
| `ghost` フィールド | `ghost even: { n % 2 ≡ 0 },` | 証明の中だけにある不変条件 | 第 15 章 |
| `ghost` メンバー（トレイト） | `ghost value: { Self → ℕ };` | 契約を書くための、証明用の値 | 第 15 章 |
| `ghost { from M use a, b };` | `ghost { from Rattle.roots.specs use IsRoot };` | 契約で使う AnTT の名前を取り込む | 第 14・17 章 |
| `impl Model for T { ghost Value = { .. }; .. }` | `ghost Value = { ℕ };` | 契約の中でこの型を何として見るか | 第 15 章 |
| `prove! { P };` | `prove! { r ≡ 42 };` | 本体の途中で事実を 1 つ主張する（実行はされない） | 第 17 章 |
| `#![targets("x86_64-linux")]` | ファイルの先頭 | 対応するターゲット（現在はこれだけ） | 第 14 章 |
| `specs.名前` | `specs.larger x y` | 自分のクレートの `specs/` にある AnTT の定義 | 第 13 章 |

さらに、ディレクトリが 2 つ増えます。

| フォルダ | 中身 |
|---|---|
| `specs/` | 契約が使う定義（仕様）。AnTT で書く |
| `proofs/` | 証明。AnTT で書く |

> 契約の中で使う `→`（ならば）、`≡`（等しい）、`λ`（無名関数）、`ℕ`（自然数）などの記号は、第 7 章で一つずつ説明します。いまは「`{ }` の中は別の言語」と思っておけば十分です。

### Rust にあって Rattle にないもの

[GUIDE の「What is missing」](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#what-is-missing) から、このチュートリアルに関係するものを挙げます。

- `static mut`、`union`、`asm!`、`include_bytes!`、手続きマクロ、ビルドスクリプト、パッケージマネージャ（Cargo の代わりに Bazel を使う）
- 標準ライブラリの珍しいメソッドの一部
- 巻き戻し（panic は即終了する）
- 対応ターゲットは x86-64 Linux だけ

## 6.2 演算子は証明の義務を生む

素の Rattle は、オーバーフローや範囲外アクセスを実行時に検査しません。**起こらないことを証明せよ** というゴールを作ります（[GUIDE](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md#operators-need-proofs)）。

| 書いたもの | 証明すること | ゴールの名前の例 |
|---|---|---|
| `a + b`, `a - b`, `a * b` | オーバーフローしない | `overflow_add-sum` |
| `a / b`, `a % b` | `b` が 0 でない | `nonzero_div-q` |
| `a[i]` | `i` が範囲内 | `in_bounds-a` |
| `n as u8` | 値が収まる | `cast-small` |
| `f64` の演算 | 結果が NaN でない | `not_nan_add-x` |

ゴールの名前は、値を受け取る変数の名前から付きます。たとえば次の関数は、CI で検査されている [`compiler/proving/proof-terms/tests/examples/scalars/ranges`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/proving/proof-terms/tests/examples/scalars/ranges/src/lib.rt) から引用したものです。

```rattle
fn third(all: &[u8]) -> u8
    requires { length all.now ≡ 4 }
{
    all[2]
}
```

`all[2]` は範囲内でなければなりません。それを保証するのが前提条件 `requires { length all.now ≡ 4 }` です。証明側（`proofs/Lib.antt`）では、ゴール `in_bounds-all` に `omega` で答えています。

```antt
pub third {𝓁} : third-needs {𝓁}
third = record { in_bounds-all = λ known. omega known.requires }
```

`known.requires` が「長さは 4」という事実で、`omega` がそこから `2 < 4` を導きます。読み方は第 13 章で詳しく説明します。いまは「演算子 1 個につきゴールが 1 個でき、それに証明で答える」と覚えておけば十分です。

ラップさせたいときは `wrapping_add` などのメソッドを使います。

## 6.3 型は既定で線形

Rattle の型は 3 種類に分かれます。

- **線形（既定）**：値はちょうど 1 回消費しなければならない。スコープの外に出て消えるとエラーになる
- **`Drop`**：Rust の普通の型と同じく、スコープを出ると drop される
- **`Copy`**：自由に複製できる

ですから、自分で定義した構造体を Rust と同じように使うには `#[derive(Drop)]` を付けます。

```rattle
#[derive(Drop)]
struct Pause {
    is_over: bool,
}
```

型パラメータも既定で線形なので、ジェネリックなコードで `T` を捨てるなら `T: Drop` という境界が要ります。クロージャなら `impl Fn(u8) + Drop`、トレイトオブジェクトなら `Box<dyn S + Drop>` です。

## 6.4 関数の「性質」を属性で約束する

| 属性 | 意味 |
|---|---|
| なし | 未定義動作はない。panic や無限ループはありうる |
| `#[never_panics]` | panic しない |
| `#[total]` | panic せず、必ず止まる（入出力はしない） |
| `#[unconfined]` | 任意の入出力や終了をしてよい（`println!` に必要） |

クレート全体に `#![total]` と書けば、すべての関数が既定で total になります。`#[total]` な関数の `while` / `loop` には、止まることを示す **測度**（だんだん減る自然数）を与えます（第 14 章）。

panic は巻き戻しをせず、`SIGILL` でプロセスを即座に止めます。

## 6.5 契約は AnTT の命題

契約の中身（`{ ... }` の中）は Rattle ではなく **AnTT の命題** で、実行されることはありません。Rattle の値は、契約の中では数学的な値として見えます（[`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md) の表から抜粋）。

| コード | 契約の中での見え方 |
|---|---|
| `u8`〜`u64`, `usize` | `ℕ`（自然数）。`-` は 0 で止まる |
| `i32` など | `ℤ`。`x <ℤ pos 100` のように専用の演算子を使う |
| `bool` | `Bool`。命題ではないので `b ≡ true` と書く |
| `Vec<T>`, `[T; N]`, スライス | `List T` |
| `x: &T` | `x.now`（指している値） |
| `x: &mut T` | `x.old`（呼び出し前）と `x.new`（借用が終わったとき） |
| 戻り値 | `result` |
| `f(a, b)`, `xs.len()` | `f a b`, `length xs.now`。演算子の前後には必ず空白を入れる |

たとえば `Vec::push` の契約は「新しいベクタは、古いベクタの末尾に `value` を足したもの」と読めます。

```rattle
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }
```

契約を読み書きするには、AnTT の記法と、命題・証明の考え方が要ります。そこで第 II 部では、Rattle をいったん離れて AnTT だけを学びます。

## やってみよう

1. 6.2 の `third` で、`requires` の 4 を 2 に変えるとどうなるでしょう。`all[2]` のゴールが証明できなくなるはずです。
2. `#[derive(Drop)]` を外した構造体をローカル変数に入れ、使わずに関数を抜けてみましょう。線形型のエラーが出ます。
