# 第 2 章 Rust 入門 1：値・変数・型・関数・制御構文

> English version → [Chapter 2 Rust basics 1: values, variables, types, functions and control flow](../docs/02-rust-basics.md)

Rattle のコードの部分は、Rust の文法をそのまま使います。そこで第 2〜4 章では、Rust を知らない人のために、Rust の文法を必要な分だけ説明します。Rattle を学ぶのに Rust の全部は要りません。この 3 章で扱う範囲が分かれば、第 5 章以降のコードが読めます。

各節の終わりに **「Rattle では」** という囲みを置き、同じ機能が Rattle でどう変わるかを書きます。Rust と Rattle の違いは、第 6 章にも一覧表でまとめます。

## 2.0 例の動かし方

この章の例は [`rust/examples/`](../rust/examples) にあり、普通の Rust（`cargo`）で動きます。Rattle のコンパイラは要らないので、Mac でも試せます。

```sh
# Rust が入っていなければ https://rustup.rs の手順で入れる
cd rust
cargo run --example e02_values
cargo run --example e02_control
```

この章で使うのは、Rattle の Rust 方言（第 5 章）でも動く機能だけです。

## 2.1 最初のプログラム

```rust
fn main() {
    println!("{} apples cost {} yen", 3, 3 * 120);
}
```

| 部分 | 意味 |
|---|---|
| `fn main() { ... }` | プログラムは `main` という関数から始まる。`fn` は関数を定義するキーワード |
| `println!(...)` | 1 行表示する。名前の後の `!` は、関数ではなく **マクロ** であることを表す |
| `"... {} ..."` | `{}` の位置に、後ろの値が順に入る |
| `;` | 文の終わり |

## 2.2 変数：`let` と `mut`

[`e02_values.rs`](../rust/examples/e02_values.rs) の前半です。

```rust
// `let` makes a variable. Its type is inferred
let apples = 3;
let price: u32 = 120; // or written out
println!("{} apples cost {} yen", apples, apples * price);

// A variable can't change unless it is marked `mut`
let mut count = 0;
count += 1;
count += 1;
println!("count = {count}");
```

```
3 apples cost 360 yen
count = 2
```

- `let 名前 = 値;` で変数を作ります。`let 名前: 型 = 値;` と書けば型を明示できます。
- **Rust の変数は、既定では値を変えられません。** 変えたい変数には `let mut` と書きます。`mut` を付けずに `count += 1` と書くと、コンパイルエラーになります。
- `{count}` のように、`{}` の中に変数名を直接書くこともできます。
- `//` から行末まではコメントです。

> **Rattle では**：同じです。ただし、ループの中で変わる変数（`mut` の変数）は、証明のときに「ループの頭でのその変数の値」として不変条件に登場します（第 14 章の `now.count`）。

## 2.3 型

```rust
let small: u8 = 255; // an unsigned integer from 0 to 255
let big: u64 = 10_000_000_000; // `_` only makes it easier to read
let index: usize = 2; // for indices and lengths
let signed: i32 = -42; // a signed integer
let ratio: f64 = 0.5; // a floating-point number
let ok: bool = true;
let letter: char = 'A';
let name: &str = "Rattle"; // a string slice
```

| 型 | 中身 | 範囲 |
|---|---|---|
| `u8`, `u16`, `u32`, `u64` | 符号なし整数（u = unsigned、数字はビット数） | `u8` は 0〜255、`u32` は 0〜4294967295 |
| `i8`〜`i64` | 符号付き整数 | `i32` は約 ±21 億 |
| `usize` | 添字や長さに使う符号なし整数 | 64 ビットの機械では `u64` と同じ |
| `f32`, `f64` | 浮動小数点数 | |
| `bool` | 真偽値 | `true` か `false` |
| `char` | 1 文字 | `'A'` |
| `&str` | 文字列（の借用。第 4 章） | `"Rattle"` |

型の変換は `as` で明示します。暗黙の変換はありません。

```rust
let total = small as u32 + 1; // 256 doesn't fit in a u8
```

同じ名前の変数を `let` で作り直すこともできます（**シャドーイング**）。

```rust
let text = "42";
let text: u32 = text.parse().unwrap();
```

`text.parse()` は文字列を数に変換し、「成功したか失敗したか」を返します（第 3 章の `Result`）。`.unwrap()` は、成功なら中身を取り出し、失敗なら panic（プログラムを異常終了）させます。

> **Rattle では**：
> - 契約の中では、`u8`〜`u64` と `usize` はすべて **自然数 `ℕ`**、符号付き整数は **整数 `ℤ`** として見えます（第 6 章）。`u8` という型は「その値が 0〜255 にある」という事実として証明に渡されます。
> - 素の Rattle では、`small as u32 + 1` の `+` は「オーバーフローしない」ことを、`x as u8` は「値が収まる」ことを、それぞれ **証明する義務** になります（Rust では実行時にラップするか panic します）。
> - `.unwrap()` の panic も、`#[total]` な関数では「起こらないことを証明せよ」というゴールになります。

## 2.4 関数

[`e02_control.rs`](../rust/examples/e02_control.rs) です。

```rust
// fn name(argument: type, ...) -> result type { body }
fn add(a: u32, b: u32) -> u32 {
    a + b // the last expression, with no semicolon, is the result
}
```

- 引数には必ず型を書きます。
- `-> u32` が戻り値の型です。
- **本体の最後の式（セミコロンを付けない）が戻り値になります。** `a + b;` とセミコロンを付けると「何も返さない文」になり、型エラーになります。

Rust では、`if` も値を持つ **式** です。

```rust
fn larger(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}
```

これは「`x < y` なら `y`、そうでなければ `x`」という値です。他の言語の三項演算子 `x < y ? y : x` に当たります。

> **Rattle では**：この `larger` は、第 13 章で最初に証明する関数 `max` と同じ形です。Rattle では、関数のシグネチャと本体の間に **契約** を書けます。
>
> ```rattle
> #[total]
> pub fn max(x: u8, y: u8) -> u8
>     ensures { result ≡ specs.larger x y }
> {
>     if x < y { y } else { x }
> }
> ```
>
> `ensures { ... }` は「戻ったときに成り立つこと」で、中身は Rust ではなく AnTT の式です（第 7 章から学びます）。`#[total]` は「panic せず必ず止まる」という約束です。

## 2.5 繰り返し：`while`・`for`・`loop`

```rust
fn first_even(limit: u32) -> u32 {
    let mut n = 1;
    while n <= limit {
        if n % 2 == 0 {
            return n;
        }
        n += 1;
    }
    0
}
```

- `while 条件 { ... }`：条件が真の間、繰り返します。
- `return 値;`：その場で関数から戻ります。
- `%` は余り、`==` は等しい、`<=` は以下、`+=` は「足して代入」です。

```rust
let mut sum = 0;
for i in 0..5 {
    sum += i;
}
```

`for 変数 in 範囲 { ... }` は、範囲やコレクションの要素を順にたどります。`0..5` は 0, 1, 2, 3, 4（5 は含まない）です。

```rust
let mut x = 1;
let power = loop {
    x *= 2;
    if x > 100 {
        break x;
    }
};
```

`loop` は `break` するまで回り続けます。`break x` と値を付けると、それが `loop` 式全体の値になります。

```
add(2, 3) = 5
larger(7, 4) = 7
first_even(9) = 2
sum of 0 to 4 = 10
first power of 2 above 100 = 128
```

> **Rattle では**：ループが最も証明に手間のかかるところです。
> - ループごとに **不変条件**（毎回のループの頭で成り立つ事実）を `proofs/Invariants.antt` に書きます。
> - `#[total]` な関数の `while` と `loop` には、**測度**（毎回減る自然数）も書きます。止まることの証明です。`for` は要素の数で止まるので、ふつうは要りません。
> - ループには名前が付きます。`for i in ...` なら `loop-i`、`while n <= limit` なら条件で最初に読む変数から `loop-n` です。
>
> 詳しくは第 14 章で扱います。

## やってみよう

1. `e02_values.rs` で、`let mut count` の `mut` を消して `cargo run` してみましょう。コンパイラが何と言うか読んでください。
2. `add` の本体を `a + b;` に変えるとどうなるでしょう。
3. 関数 `fn inc(x: u8) -> u8 { x + 1 }` を足し、`main` で `inc(255)` を表示してみましょう。実行すると `attempt to add with overflow` で panic します（`cargo run` のデバッグビルドは、オーバーフローを実行時に検査する）。素の Rattle なら、これは実行時ではなく **証明の段階** で、「`x + 1` がオーバーフローしないことを示せない」と拒否されます。
