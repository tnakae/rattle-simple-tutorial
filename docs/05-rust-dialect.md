# Chapter 5 A first program in the Rust dialect

> 日本語版はこちら → [第 5 章 Rust 方言で最初のプログラム](../docs_ja/05-rust-dialect.md)

Now the Rust code from chapters 2 to 4 runs under the Rattle compiler.

Rattle has a Rust **dialect**: a mode in which code written as Rust is treated by Rattle under Rust's own conventions. Write `#![dialect(Rust)]` at the top of a file (or give it the extension `.rs`), and that module behaves like this.

> `#![...]` is an attribute on the whole file (module), and `#[...]` is one on the single item just below it (chapter 3, 3.3).

- An overflow or an index out of range panics at run time (as in Rust)
- Floating-point numbers may be NaN
- Every declared type can be dropped
- `main` is `#[unconfined]` by default (a mark that says it may do input, output and exit freely), so `println!` and the like can be used freely

Even so, Rattle proves that **the program is safe** (it has no undefined behaviour), **with no contracts and no handwritten proofs**. Only safety is proved, though. Not panicking, stopping, and printing the right output are not guaranteed.

## 5.1 Copying out 1: hello

Copy [`rattle/tests/programs/hello/src/main.rt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/programs/hello/src/main.rt) as it is. Make it as `hello/src/main.rt` in your own module (chapter 1, 1.4).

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

Inside `rattle/` of the Rattle repository, `bazel run //tests/programs/hello` runs the same thing.

## 5.2 Copying out 2: a reverse Polish calculator

Next is [`rattle/tests/first_programs/rpn/src/main.rt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/first_programs/rpn/src/main.rt). It uses a good range of Rust: `enum`, `match`, iterators, closures, `Result`, `let ... else` and slice patterns.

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

Its output should match [`expected.txt`](https://github.com/anthropics/rattle/blob/main/rattle/tests/first_programs/rpn/expected.txt).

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

That this build goes through means Rattle has proved that **this program has no undefined behaviour**. But `left + right` can overflow on large numbers and panic, and that is outside what is proved.

## 5.3 Going fast without proofs

Skipping the proof checks makes builds faster (and guarantees nothing). Without Bazel, it goes like this ([`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-without-proofs)).

```sh
cd ../rattle/rattle      # rattle/ in the Rattle repository
bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
build/rattle build --unproved --crate-name rpn --output build/rpn \
    --library-crates core,os,access,heap,global,alloc,std \
    $(for c in core os access heap global alloc std; do echo $c=bazel-bin/library/$c/$c.rti; done) \
    rpn=tests/first_programs/rpn/src/main.rt,core,std
build/rpn
```

With `--watch` it rebuilds every time you save a file.

## 5.4 More programs to copy out

[`rattle/tests/first_programs`](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs) has about 30 ordinary programs, each with nothing more than `#![dialect(Rust)]` added as its first line. Here they are, shortest first.

| Program | What to look at |
|---|---|
| `word_frequency` | string processing, `HashMap` |
| `fraction_arithmetic` | structs and implementing operators |
| `prime_explorer` | writing your own `Iterator`, `step_by`, `windows` |
| `game_of_life` | two-dimensional arrays |
| `generic_search_tree` | generics and `Box` |

## Try it

1. What happens if you add `"9223372036854775807 1 +"` to the inputs of `rpn` and run it? The build goes through, but it panics when run (it stops with `SIGILL`). See for yourself what "safe" guarantees and what it doesn't.
2. The next chapter drops the dialect. As an experiment, delete `#![dialect(Rust)]`, build, and look at how many errors and proof goals appear (no need to fix them yet).
