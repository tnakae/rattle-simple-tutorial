# Chapter 3 Rust basics 2: ownership, borrowing, structs and enums

> 日本語版はこちら → [第 3 章 Rust 入門 2](../docs_ja/03-rust-ownership.md)

This chapter covers **ownership and borrowing**, which are particular to Rust, and **structs and enums**, which build data. Proofs in Rattle lean heavily on ownership.

```sh
cd rust
cargo run --example e03_ownership
cargo run --example e03_structs
cargo run --example e03_enums
```

## 3.1 Ownership: every value has one owner

The first half of `main` in [`e03_ownership.rs`](../rust/examples/e03_ownership.rs):

```rust
// A `Copy` type such as an integer is copied when assigned
let a = 5;
let b = a;
println!("a = {a}, b = {b}");

// A String or a Vec is moved when assigned, and the old variable can't be used
let s1 = String::from("hello");
let s2 = s1; // ownership moves to s2 here
// println!("{s1}");  // <- compile error: s1 can't be used any more
let s3 = s2.clone(); // `clone` makes a copy
println!("s2 = {s2}, s3 = {s3}");
```

Every value in Rust has **exactly one owner**.

- `let s2 = s1;` doesn't copy the string. It **moves** the ownership from `s1` to `s2`. Using `s1` after that is a compile error.
- Small, simple types such as integers and `bool` are **`Copy`**: assigning one copies it, so the old variable can still be used.
- Call `.clone()` when you want a full duplicate.
- When the owning variable goes out of scope (the `{ }` around it), the value is cleaned up automatically (**drop**).

`String::from("hello")` means "call `from`, an associated function of the type `String`". Read `::` as "the one inside".

## 3.2 Borrowing: `&` and `&mut`

Moving the owner every time a value is passed would be awkward, so a value can be **lent** (borrowed).

```rust
fn total_length(words: &Vec<String>) -> usize {
    // Borrowed with `&`, so it only reads. The caller keeps ownership
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}

fn shout(words: &mut Vec<String>) {
    // Borrowed with `&mut`, so it may change it
    words.push(String::from("!"));
}

fn consume(words: Vec<String>) -> usize {
    // Taken by value (moved), so this function becomes the owner
    words.len()
} // `words` is dropped here
```

```rust
let mut words = vec![String::from("rattle"), String::from("antt")];
println!("total length = {}", total_length(&words)); // a shared borrow
shout(&mut words); // a mutable borrow
println!("words = {:?}", words);
let n = consume(words); // a move
```

```
a = 5, b = 5
s2 = hello, s3 = hello
total length = 10
words = ["rattle", "antt", "!"]
count = 3
```

| Written | Name | What you may do |
|---|---|---|
| `T` | a move (ownership) | You become the owner and may do as you like, but the old variable can no longer be used |
| `&T` | a shared borrow | Only read. It may be lent to any number of borrowers at once |
| `&mut T` | a mutable borrow | You may change it. But it can be lent to only one borrower at a time, and nobody else may touch it meanwhile |

The compiler (the **borrow checker**) enforces this rule of "one writer, or any number of readers". That guarantees there are no data races and no accesses to freed memory.

`vec![...]` is a macro that makes a `Vec`, and `{:?}` is the debug format.

> **In Rattle**:
> - The rules of ownership and borrowing are the same as in Rust. Whatever the borrow checker can show needs no proof from you.
> - Inside contracts, borrows look like this.
>
>   | Argument | How it looks in a contract |
>   |---|---|
>   | `x: &T` | `x.now`: the value it points to |
>   | `x: &mut T` | `x.old`: the value before the call, `x.new`: the value when the borrow ends |
>
>   For example, the contract of `Vec::push` is `ensures { self.new ≡ self.old ++ [ value ] }` (the new list is the old one with `value` added at the end). Because of `&mut`, a contract can compare "before" and "after".
> - **Types are linear by default.** In Rust a value is dropped silently when it goes out of scope. In plain Rattle, a type you define yourself is an **error to throw away** unless it has `#[derive(Drop)]` (it has to be used up somewhere).

## 3.3 Structs and methods

From [`e03_structs.rs`](../rust/examples/e03_structs.rs):

```rust
#[derive(Debug, Clone, Copy)] // implements printing and copying for us
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // A function with no `self` (an associated function). Call it as Point::new(1, 2)
    fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    // `&self`: a method that only reads
    fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }

    // `&mut self`: a method that changes the value
    fn shift(&mut self, dx: i32) {
        self.x += dx;
    }
}
```

```rust
let mut p = Point::new(3, -4);
println!("distance of {:?} = {}", p, p.manhattan());
p.shift(2);
println!("shifted: {:?}", p);
```

```
distance of Point { x: 3, y: -4 } = 7
shifted: Point { x: 5, y: -4 }
```

- `struct Name { field: type, ... }` defines a struct. Make a value with `Point { x: 3, y: -4 }`, and read a field with `p.x`. `Point { x, y }` is short for `Point { x: x, y: y }`.
- Inside `impl Type { ... }` go the functions (methods) of that type.
- A method whose first argument is `&self` only reads, and one with `&mut self` changes the value. Call it as `p.manhattan()`. A function that takes no `self` is called as `Point::new(...)`.
- `#[derive(...)]` is an **attribute**. It has common features (here printing with `Debug`, and copying with `Clone` and `Copy`) implemented automatically.

> **In Rattle**:
> - `#[derive(Drop)]` becomes necessary (see linear types in 3.2). Here is the example from chapter 15.
>
>   ```rattle
>   #[derive(Drop)]
>   #[total]
>   pub struct Tally {
>       count: u8,
>   }
>   ```
>
> - A struct can carry an invariant in a **ghost field** (a field that exists only in proofs). You can also choose its **model** (what the type is seen as inside contracts).
>
>   ```rattle
>   #[derive(Drop)]
>   pub struct Even {
>       n: u8,
>       ghost even: { n % 2 ≡ 0 },   // the invariant "n is even"
>   }
>   ```
>
> - In plain Rattle, `self.x += dx` needs a proof that it doesn't overflow.

## 3.4 Enums and match

From [`e03_enums.rs`](../rust/examples/e03_enums.rs):

```rust
#[derive(Debug)]
enum Shape {
    Circle(u32),    // radius
    Rect(u32, u32), // width and height
}

fn area3(shape: &Shape) -> u32 {
    // A match that leaves out a case doesn't compile
    match shape {
        Shape::Circle(r) => 3 * r * r,
        Shape::Rect(w, h) => w * h,
    }
}
```

- An `enum` is a type that is one of several shapes. A value of `Shape` is either `Shape::Circle(2)` or `Shape::Rect(3, 4)`. Each shape (**variant**) can hold data.
- `match value { pattern => expression, ... }` splits on the shape of the value. The pattern `Shape::Circle(r)` means "if it is a `Circle`, call what is inside `r`".
- **Leaving out a case is a compile error.**

> **In Rattle**: `match` is the same. In proofs, which way a `match` or an `if` went is handed over as a "branch", and you prove each case (`elim known.if-x-y.branch [ inl way ↦ ... | inr way ↦ ... ]` in chapter 13). AnTT also has `data`, the counterpart of `enum`, and case splits, the counterpart of `match` (chapter 9).

## 3.5 Option: a value may be missing

```rust
// Option<T>: a value that is there (Some) or not (None)
fn find(items: &[u32], key: u32) -> Option<usize> {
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

`Option<usize>` is an enum in the standard library that looks like this (`T` is the type of what is inside; it is a generic, from chapter 4).

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Rust has no `null`. "It may not be found" is said by the type, and the caller is made to split on the cases.

```rust
match find(&items, 8) {
    Some(i) => println!("8 is at index {i}"),
    None => println!("8 isn't there"),
}
if let Some(i) = find(&items, 21) {
    println!("21 is at index {i}");
} else {
    println!("21 isn't there");
}
```

`if let pattern = value { ... } else { ... }` is a short way to pick out just one shape.

## 3.6 Result and `?`: things may fail

```rust
// Result<T, E>: success (Ok) or failure (Err)
fn divide(a: u32, b: u32) -> Result<u32, String> {
    if b == 0 {
        Err(String::from("can't divide by 0"))
    } else {
        Ok(a / b)
    }
}

// `?` returns an Err at once, and takes the value out of an Ok
fn divide_twice(a: u32, b: u32) -> Result<u32, String> {
    let once = divide(a, b)?;
    let twice = divide(once, b)?;
    Ok(twice)
}
```

```
area of Circle(2) is about 12
area of Rect(3, 4) is about 12
8 is at index 1
21 isn't there
Ok(4)
Err("can't divide by 0")
```

`Result<T, E>` is an enum that is `Ok(T)` on success and `Err(E)` on failure. A `?` passes a failure straight back to the caller.

> **In Rattle**:
> - `Option` and `Result` can be used as they are. Inside contracts they are written without parentheses: `Some i`, `None`, `Ok v`, `Err e`. For example, the contract of `find` is this (chapter 14).
>
>   ```rattle
>   ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
>   ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
>   ```
>
>   Read them as "for every `i`, if the result is `Some i`, then item `i` is `key`" and "if the result is `None`, then no item `i` is `key`". `→` is "implies". Reading these is the goal of chapter 7.
> - In plain Rattle, `items[i]` needs a proof that `i` is in range. The condition `while i < items.len()` is the reason it is.
> - `a / b` needs a proof that `b` isn't 0. The `if b == 0` splits on it, so on the `else` side that is known.

## Try it

1. In `e03_ownership.rs`, turn on the commented-out `println!("{s1}");`, compile, and read the error (`value borrowed here after move`).
2. What happens if you remove `Shape::Rect(w, h) => w * h,` from the `match` in `area3`? (`non-exhaustive patterns`)
3. Add `Square(u32)` to `Shape` and fix `area3`.
