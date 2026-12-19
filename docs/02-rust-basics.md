# Chapter 2 Rust basics 1: values, variables, types, functions and control flow

> 日本語版はこちら → [第 2 章 Rust 入門 1](../docs_ja/02-rust-basics.md)

The code part of Rattle uses Rust syntax as it is. So chapters 2 to 4 explain as much Rust as you need, for readers who don't know Rust. You don't need all of Rust to learn Rattle. Once you understand what these three chapters cover, you can read the code from chapter 5 on.

Each section ends with a **"In Rattle"** box that says how the same feature changes in Rattle. Chapter 6 also gathers the differences between Rust and Rattle into tables.

## 2.0 Running the examples

The examples of this chapter are in [`rust/examples/`](../rust/examples) and run with ordinary Rust (`cargo`). They need no Rattle compiler, so you can try them on a Mac.

```sh
# If Rust isn't installed, follow the steps at https://rustup.rs
cd rust
cargo run --example e02_values
cargo run --example e02_control
```

This chapter uses only features that also work in Rattle's Rust dialect (chapter 5).

## 2.1 A first program

```rust
fn main() {
    println!("{} apples cost {} yen", 3, 3 * 120);
}
```

| Part | Meaning |
|---|---|
| `fn main() { ... }` | A program starts at the function `main`. `fn` is the keyword that defines a function |
| `println!(...)` | Prints one line. The `!` after the name says it is a **macro**, not a function |
| `"... {} ..."` | The values after the string go into the `{}` places, in order |
| `;` | The end of a statement |

## 2.2 Variables: `let` and `mut`

The first half of [`e02_values.rs`](../rust/examples/e02_values.rs):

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

- `let name = value;` makes a variable. `let name: type = value;` writes its type out.
- **A Rust variable can't be changed by default.** Write `let mut` for one you want to change. Writing `count += 1` without `mut` is a compile error.
- You can also put the variable's name inside the braces, as in `{count}`.
- From `//` to the end of the line is a comment.

> **In Rattle**: the same. But a variable that changes inside a loop (a `mut` variable) appears in proofs as "its value at the head of the loop", inside the loop invariant (`now.count` in chapter 14).

## 2.3 Types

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

| Type | What it holds | Range |
|---|---|---|
| `u8`, `u16`, `u32`, `u64` | unsigned integers (u for unsigned; the number is the bit width) | `u8` is 0 to 255, `u32` is 0 to 4294967295 |
| `i8` to `i64` | signed integers | `i32` is about ±2.1 billion |
| `usize` | the unsigned integer for indices and lengths | the same as `u64` on a 64-bit machine |
| `f32`, `f64` | floating-point numbers | |
| `bool` | truth values | `true` or `false` |
| `char` | one character | `'A'` |
| `&str` | a string (borrowed; chapter 4) | `"Rattle"` |

Conversions are written out with `as`. There are no implicit conversions.

```rust
let total = small as u32 + 1; // 256 doesn't fit in a u8
```

You can also make a new variable with the same name using `let` (**shadowing**).

```rust
let text = "42";
let text: u32 = text.parse().unwrap();
```

`text.parse()` turns a string into a number and returns whether it succeeded or failed (`Result`, in chapter 3). `.unwrap()` takes the value out on success, and panics (ends the program abnormally) on failure.

> **In Rattle**:
> - Inside contracts, `u8` to `u64` and `usize` are all seen as **natural numbers `ℕ`**, and signed integers as **integers `ℤ`** (chapter 6). The type `u8` reaches proofs as the fact that the value is between 0 and 255.
> - In plain Rattle, the `+` in `small as u32 + 1` is an **obligation to prove** that it doesn't overflow, and `x as u8` is one to prove that the value fits (Rust wraps around or panics at run time).
> - The panic in `.unwrap()` also becomes a goal, "prove it doesn't happen", in a `#[total]` function.

## 2.4 Functions

From [`e02_control.rs`](../rust/examples/e02_control.rs):

```rust
// fn name(argument: type, ...) -> result type { body }
fn add(a: u32, b: u32) -> u32 {
    a + b // the last expression, with no semicolon, is the result
}
```

- Every argument has its type written out.
- `-> u32` is the type of the result.
- **The last expression of the body (with no semicolon) is the result.** Writing `a + b;` with a semicolon makes it a statement that returns nothing, and that is a type error.

In Rust, `if` is an **expression** too, with a value.

```rust
fn larger(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}
```

Its value is "`y` if `x < y`, otherwise `x`". It is what other languages write as the ternary `x < y ? y : x`.

> **In Rattle**: this `larger` has the same shape as `max`, the first function proved in chapter 13. In Rattle you can write a **contract** between a function's signature and its body.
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
> `ensures { ... }` is what holds when the function returns, and what is inside is an AnTT expression, not Rust (you learn AnTT from chapter 7). `#[total]` is the promise that it doesn't panic and always stops.

## 2.5 Repetition: `while`, `for` and `loop`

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

- `while condition { ... }` repeats while the condition is true.
- `return value;` returns from the function at once.
- `%` is the remainder, `==` is equal, `<=` is at most, and `+=` adds and assigns.

```rust
let mut sum = 0;
for i in 0..5 {
    sum += i;
}
```

`for variable in range { ... }` walks through the elements of a range or a collection. `0..5` is 0, 1, 2, 3, 4 (5 is left out).

```rust
let mut x = 1;
let power = loop {
    x *= 2;
    if x > 100 {
        break x;
    }
};
```

`loop` goes round until a `break`. With a value, as in `break x`, that value becomes the value of the whole `loop` expression.

```
add(2, 3) = 5
larger(7, 4) = 7
first_even(9) = 2
sum of 0 to 4 = 10
first power of 2 above 100 = 128
```

> **In Rattle**: loops are where proofs take the most work.
> - For each loop you write an **invariant** (a fact that holds at the head of the loop every time) in `proofs/Invariants.antt`.
> - A `while` or `loop` in a `#[total]` function also needs a **measure** (a natural number that goes down every time). It proves the loop stops. A `for` stops after its elements run out, so it usually needs none.
> - Loops get names. `for i in ...` is `loop-i`, and `while n <= limit` is `loop-n`, after the first variable its condition reads.
>
> Chapter 14 covers this in detail.

## Try it

1. In `e02_values.rs`, remove the `mut` from `let mut count` and run `cargo run`. Read what the compiler says.
2. What happens if you change the body of `add` to `a + b;`?
3. Add a function `fn inc(x: u8) -> u8 { x + 1 }` and print `inc(255)` in `main`. When run, it panics with `attempt to add with overflow` (the debug build of `cargo run` checks for overflow at run time). In plain Rattle this is rejected **at the proof stage** rather than at run time: there is no way to show that `x + 1` doesn't overflow.
