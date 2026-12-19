# Chapter 4 Rust basics 3: Vec, slices, traits, generics and closures

> 日本語版はこちら → [第 4 章 Rust 入門 3](../docs_ja/04-rust-collections.md)

This chapter ends the Rust basics. It covers sequences (`Vec` and slices), operations shared by types (traits), code that takes types as arguments (generics), and functions with no name (closures).

```sh
cd rust
cargo run --example e04_collections
cargo run --example e04_traits
cargo run --example e04_closures
```

## 4.1 Vec, arrays and slices

`main` in [`e04_collections.rs`](../rust/examples/e04_collections.rs):

```rust
let mut v: Vec<u32> = Vec::new();
v.push(10);
v.push(20);
v.push(30);
println!("v = {:?}, length {}, first {}", v, v.len(), v[0]);
let last = v.pop(); // an Option<u32>
println!("pop -> {:?}, left {:?}", last, v);
```

```
v = [10, 20, 30], length 3, first 10
pop -> Some(30), left [10, 20]
```

| Type | What it holds | Example |
|---|---|---|
| `Vec<T>` | a sequence that grows and shrinks (and owns its elements) | `Vec::new()`, `vec![1, 2, 3]` |
| `[T; N]` | an array of fixed length `N` | `[3, 9, 1, 12, 7]` |
| `&[T]` | part or all of a sequence, **borrowed** (a slice) | `&v`, `&readings[0..3]` |

The `<u32>` is a **type argument** that gives the type of the elements (generics, in 4.3). `v[0]` reads an element by its index, and panics if the index is out of range. The sequence may be empty, so `v.pop()` returns an `Option`.

Function arguments usually take `&[T]` (a slice), because then both a `Vec` and an array can be passed.

```rust
// &[u32] borrows a run of u32s (a slice). A Vec or an array can be passed
fn count_above(readings: &[u32], limit: u32) -> usize {
    let mut count = 0;
    for &x in readings {
        if x > limit {
            count += 1;
        }
    }
    count
}

fn small(items: &[u32], limit: u32) -> Vec<u32> {
    let mut kept = Vec::new();
    for &x in items {
        if x < limit {
            kept.push(x);
        }
    }
    kept
}
```

`for &x in readings` takes each element of the sequence in turn (as a borrow), and the pattern `&x` takes the value inside out into `x`.

```
numbers above 5: 3
only those below 5: [3, 1]
slice of the first 3: [3, 9, 1]
```

Strings also come as an owning `String` and a borrowed `&str`.

```rust
let mut s = String::from("Rat");
s.push_str("tle");
let view: &str = &s;
println!("{view} is {} bytes", view.len());
```

> **In Rattle**:
> - `count_above` and `small` are functions that chapter 14 **proves as they are** (with contracts added).
>
>   ```rattle
>   #[total]
>   fn count_above(readings: &[u32], limit: u32) -> usize
>       ensures { result ≡ specs.above limit readings.now }
>   ```
>
> - Inside contracts, `Vec<T>`, arrays and slices are all seen as **lists `List T`**. `readings.now` is the contents of the borrowed sequence. `v[i]` is written `get_elem? v i ≡ Some value`, and `v.len()` is written `length v`.
> - In a `for x in` loop, proofs can use **the rest of the sequence not yet processed**, under the name `x-iterator`. The invariant "what has been processed + what is left = the whole" comes naturally, so **a `for` loop over a slice is the easiest shape of loop to prove**.
> - In plain Rattle, `v[i]` needs a proof that `i < length`.
> - Inside contracts, `String` and `&str` are seen as sequences of bytes.

## 4.2 Traits: operations shared by types

From [`e04_traits.rs`](../rust/examples/e04_traits.rs). This example is a cut-down version of `rattle/tests/programs/separate`, read in chapter 15, that runs with Rust alone.

```rust
// A trait: a promise that a type has these operations
trait Score {
    fn score(&self) -> u8;
}

struct Tally {
    count: u8,
}

impl Score for Tally {
    fn score(&self) -> u8 {
        self.count
    }
}
```

- `trait Name { fn ...; }` is a promise that a type has operations with these names. It lists declarations of functions with no bodies. It is close to an interface in Java.
- `impl Trait for Type { ... }` writes the implementation for that type.

## 4.3 Generics: taking types as arguments

```rust
struct Pair<T> {
    left: T,
    right: T,
}

// `T: Score` is a bound: only types that implement Score
impl<T: Score> Score for Pair<T> {
    fn score(&self) -> u8 {
        best(&self.left, &self.right)
    }
}

fn max(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

// A generic function: it works for any type that implements Score
fn best<T: Score>(x: &T, y: &T) -> u8 {
    max(x.score(), y.score())
}
```

- The `T` in `Pair<T>` is a **type argument**. `Pair<Tally>` is "two `Tally`s", and `Pair<Pair<Tally>>` is "two `Pair<Tally>`s".
- `fn best<T: Score>(...)` is a function that works for any type `T` that implements `Score`. `T: Score` is called a **trait bound**.
- `impl<T: Score> Score for Pair<T>` is an implementation that says "if what is inside is a `Score`, so is the `Pair`".

```
best = 41
score of the nested Pair = 41
```

> **In Rattle**:
> - A trait gets a **ghost member**, and the contracts of its methods are written with it. An implementation (`impl`) can't add to a contract, so contracts go on the trait.
>
>   ```rattle
>   pub trait Score {
>       ghost value: { Self → ℕ };          // a "value" that exists only in proofs
>
>       fn score(&self) -> u8
>           ensures { result ≡ value self.now };
>   }
>   ```
>
> - Type arguments are linear by default too. Generic code that throws away a value of `T` needs the bound `T: Drop`.
> - A generic function is proved **once**, for every `T`.

## 4.4 Closures and iterators

From [`e04_closures.rs`](../rust/examples/e04_closures.rs):

```rust
fn apply_twice<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 {
    f(f(x))
}

// |arguments| body is a closure (a function with no name)
let double = |n: u32| n * 2;
println!("double(21) = {}", double(21));
println!("apply_twice(double, 5) = {}", apply_twice(double, 5));

// It can capture variables from outside
let offset = 100;
let shift = |n: u32| n + offset;
```

- `|n: u32| n * 2` is "a function that takes `n` and returns `n * 2`". It has no name, and it can be put in a variable or passed as an argument.
- `F: Fn(u32) -> u32` is the bound "something callable that takes a `u32` and returns a `u32`".

Chaining the methods of an iterator processes a sequence without writing a loop.

```rust
let words = ["apple", "kiwi", "banana", "fig"];
let long: Vec<&str> = words.iter().filter(|w| w.len() > 3).cloned().collect();
let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
let total: usize = lengths.iter().sum();
```

```
double(21) = 42
apply_twice(double, 5) = 20
shift(1) = 101
long words = ["apple", "kiwi", "banana"]
lengths = [5, 4, 6, 3], total = 18
```

| Method | Meaning |
|---|---|
| `.iter()` | borrow the elements one at a time |
| `.map(f)` | apply `f` to each element |
| `.filter(f)` | keep only the elements for which `f` is true |
| `.collect()` | gather the results into a `Vec` or the like |
| `.sum()` | add them up |

> **In Rattle**:
> - In the Rust dialect (chapter 5), the safety of chains of iterators like these is proved automatically too.
> - But **proving something about the result** is harder, because many of the library's iterators don't have functional contracts yet. In code you want to prove, use a `for` loop instead of a chain of iterators (`small` in 4.1 is `filter` + `collect` rewritten as a `for`).
> - Rattle contracts (AnTT) have functions with no name too, written `λ n. n * 2` (the counterpart of `|n| n * 2`).

## 4.5 What you can read now

`rpn` (a reverse Polish calculator), which you copy out in chapter 5, uses almost everything from these three chapters.

| Code | Section |
|---|---|
| `let mut stack = Vec::new();`, `stack.push(n)`, `stack.pop()` | 2.2, 4.1 |
| `enum Token { Number(i64), Plus, ... }` and `match token { ... }` | 3.4 |
| `fn evaluate(tokens: &[Token]) -> Result<i64, String>` | 3.6, 4.1 |
| `for &token in tokens` | 4.1 |
| `let (Some(right), Some(left)) = (stack.pop(), stack.pop()) else { ... };` | 3.5 (`else` is "if the pattern doesn't match") |
| `.map(\|word\| match word { ... }).collect()` | 4.4 |
| `#[derive(Debug, Clone, Copy, PartialEq)]` | 3.3 |

## Try it

1. Rewrite `small` without `for`, as `items.iter().filter(...).cloned().collect()`.
2. Add `fn swap(self) -> Pair<T>` (swap left and right) to `Pair<T>`. It takes `self` by value, so it can move `self.left` and `self.right` into a new `Pair`.
3. Guess the result of `apply_twice(shift, 1)`, then run it.
