# 第 5 章 Rust 方言で最初のプログラム

> English version → [Chapter 5 A first program in the Rust dialect](../docs/05-rust-dialect.md)

第 2〜4 章で学んだ Rust のコードを、今度は Rattle のコンパイラで動かします。

Rattle には Rust の **方言** があります。「方言」とは、「Rust として書いたコードを、Rust の約束事のまま Rattle で扱うモード」のことです。ファイルの先頭に `#![dialect(Rust)]` と書く（または拡張子を `.rs` にする）と、そのモジュールは次のように振る舞います。

> `#![...]` は「このファイル（モジュール）全体に付ける属性」、`#[...]` は「すぐ下の 1 つの項目に付ける属性」です（第 3 章 3.3）。

- オーバーフローや範囲外の添字は、実行時に panic する（Rust と同じ）
- 浮動小数点数は NaN になりうる
- 宣言した型はすべて drop できる
- `main` は既定で `#[unconfined]`（「入出力や終了を自由にしてよい」という印）なので、`println!` などを自由に使える

それでも Rattle は、**契約も手書きの証明もなしに、プログラムが安全であること**（未定義動作がないこと）を証明します。ただし証明されるのは安全性だけで、panic しないこと、止まること、出力が正しいことまでは保証されません。

## 5.1 写経 1：hello

[`rattle/tests/programs/hello/src/main.rt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/programs/hello/src/main.rt) をそのまま写します。自分のモジュール（第 1 章 1.4）に `hello/src/main.rt` として作ってください。

```rattle
#![dialect(Rust)]

use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let text = "hello\n";
    io::stdout().write_all(text.as_bytes())?;
    Ok(ExitCode::SUCCESS)
}
```

`hello/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "hello",
    deps = ["@rattle//library/std"],
)
```

```sh
bazel run //hello
```

Rattle のリポジトリの `rattle/` の中なら `bazel run //tests/programs/hello` でも同じものが動きます。

## 5.2 写経 2：逆ポーランド記法の電卓

次は [`rattle/tests/first_programs/rpn/src/main.rt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/first_programs/rpn/src/main.rt) です。`enum`、`match`、イテレータ、クロージャ、`Result`、`let ... else`、スライスパターンと、Rust の機能をひととおり使っています。

```rattle
#![dialect(Rust)]

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(i64),
    Plus,
    Minus,
    Times,
    Divide,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    input
        .split_whitespace()
        .map(|word| match word {
            "+" => Ok(Token::Plus),
            "-" => Ok(Token::Minus),
            "*" => Ok(Token::Times),
            "/" => Ok(Token::Divide),
            _ => word
                .parse()
                .map(Token::Number)
                .map_err(|e| format!("bad token '{word}': {e}")),
        })
        .collect()
}

fn evaluate(tokens: &[Token]) -> Result<i64, String> {
    let mut stack = Vec::new();
    for &token in tokens {
        if let Token::Number(n) = token {
            stack.push(n);
            continue;
        }
        let (Some(right), Some(left)) = (stack.pop(), stack.pop()) else {
            return Err(format!("not enough operands for {token:?}"));
        };
        let value = match token {
            Token::Plus => left + right,
            Token::Minus => left - right,
            Token::Times => left * right,
            Token::Divide if right == 0 => return Err("division by zero".into()),
            Token::Divide => left / right,
            Token::Number(_) => unreachable!(),
        };
        stack.push(value);
    }
    match stack.as_slice() {
        [result] => Ok(*result),
        [] => Err("empty expression".to_string()),
        rest => Err(format!("leftover values: {rest:?}")),
    }
}

fn main() {
    let inputs = ["3 4 +", "12 2 5 * - 7 *", "-9 2 /", "1 0 /", "8 +", "2 two *", "1 2 3 +", ""];
    for input in inputs {
        match tokenize(input).and_then(|tokens| evaluate(&tokens)) {
            Ok(value) => println!("{input:?} = {value}"),
            Err(message) => println!("{input:?} failed: {message}"),
        }
    }
}
```

実行結果は [`expected.txt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/first_programs/rpn/expected.txt) と同じになるはずです。

```
"3 4 +" = 7
"12 2 5 * - 7 *" = 14
"-9 2 /" = -4
"1 0 /" failed: division by zero
"8 +" failed: not enough operands for Plus
"2 two *" failed: bad token 'two': invalid digit found in string
"1 2 3 +" failed: leftover values: [1, 5]
"" failed: empty expression
```

このビルドが通ったということは、Rattle が **このプログラムに未定義動作がないこと** を証明したということです。ただ、`left + right` は大きな数でオーバーフローして panic しえますし、それは証明の対象外です。

## 5.3 証明を省いて速く回す

証明の検査を省けばビルドは速くなります（何も保証されなくなります）。Bazel を使わないなら次のとおりです（[`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-without-proofs)）。

```sh
cd ../rattle/rattle      # Rattle のリポジトリの rattle/
bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
build/rattle build --unproved --crate-name rpn --output build/rpn \
    --library-crates core,os,access,heap,global,alloc,std \
    $(for c in core os access heap global alloc std; do echo $c=bazel-bin/library/$c/$c.rti; done) \
    rpn=tests/first_programs/rpn/src/main.rt,core,std
build/rpn
```

`--watch` を付ければ、ファイルを保存するたびに作り直します。

## 5.4 ほかの写経題材

[`rattle/tests/first_programs`](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs) には、同じく 1 行目に `#![dialect(Rust)]` を足しただけの普通のプログラムが 30 本ほどあります。短いものから順に挙げます。

| プログラム | 見どころ |
|---|---|
| `word_frequency` | 文字列処理、`HashMap` |
| `fraction_arithmetic` | 構造体と演算子の実装 |
| `prime_explorer` | `Iterator` の自作、`step_by`、`windows` |
| `game_of_life` | 2 次元配列 |
| `generic_search_tree` | ジェネリクスと `Box` |

## やってみよう

1. `rpn` の入力に `"9223372036854775807 1 +"` を足して実行すると、どうなるでしょうか。ビルドは通りますが、実行すると panic します（`SIGILL` で止まる）。「安全」とは何を保証し、何を保証しないのかを確かめてください。
2. 次章では方言を外します。試しに `#![dialect(Rust)]` を消してビルドし、エラーや証明のゴールがどれほど増えるか眺めておきましょう（今はまだ直さなくてかまいません）。
