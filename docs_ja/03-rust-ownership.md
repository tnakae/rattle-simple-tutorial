# 第 3 章 Rust 入門 2：所有権・借用・構造体・列挙型

> English version → [Chapter 3 Rust basics 2: ownership, borrowing, structs and enums](../docs/03-rust-ownership.md)

この章では、Rust に特有の **所有権と借用** と、データを組み立てる **構造体と列挙型** を学びます。Rattle の証明は、この所有権の仕組みに大きく頼っています。

```sh
cd rust
cargo run --example e03_ownership
cargo run --example e03_structs
cargo run --example e03_enums
```

## 3.1 所有権：値には持ち主が 1 人

[`e03_ownership.rs`](../rust/examples/e03_ownership.rs) の `main` の前半です。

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

Rust のすべての値には、**持ち主（所有者）がちょうど 1 人** います。

- `let s2 = s1;` は、文字列をコピーするのではなく、持ち主を `s1` から `s2` に **移します**（ムーブ）。その後で `s1` を使うと、コンパイルエラーになります。
- 整数や `bool` のように小さく単純な型は **`Copy`** で、代入するとコピーされるので、元の変数も使えます。
- 中身ごと複製したいときは `.clone()` を呼びます。
- 持ち主の変数がスコープ（`{ }` の範囲）を出ると、値は自動で片づけられます（**drop**）。

`String::from("hello")` は「型 `String` の関連関数 `from` を呼ぶ」という意味です。`::` は「〜の中の」と読みます。

## 3.2 借用：`&` と `&mut`

値を渡すたびに持ち主が移っては不便なので、**貸す**（借用）ことができます。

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

| 書き方 | 名前 | できること |
|---|---|---|
| `T` | ムーブ（所有） | 持ち主になる。好きにしてよいが、元の変数は使えなくなる |
| `&T` | 共有の借用 | 読むだけ。同時に何人に貸してもよい |
| `&mut T` | 可変の借用 | 書き換えてよい。ただし同時に貸せるのは 1 人だけで、その間は他の誰も触れない |

この「書き手は 1 人だけ、読み手は何人でも」という規則を、コンパイラ（**借用チェッカ**）が検査します。これでデータ競合や、解放済みのメモリへのアクセスが起きないことが保証されます。

`vec![...]` は `Vec` を作るマクロで、`{:?}` は「デバッグ用の表示」です。

> **Rattle では**：
> - 所有権と借用の規則は Rust と同じです。借用チェッカが示せることは、証明を書かなくても済みます。
> - 契約の中では、借用は次のように見えます。
>
>   | 引数 | 契約の中での見え方 |
>   |---|---|
>   | `x: &T` | `x.now`：指している値 |
>   | `x: &mut T` | `x.old`：呼び出し前の値、`x.new`：借用が終わったときの値 |
>
>   たとえば `Vec::push` の契約は `ensures { self.new ≡ self.old ++ [ value ] }`（新しい列は、古い列の末尾に `value` を足したもの）です。`&mut` があるので、「前」と「後」を比べる契約が書けます。
> - **型は既定で線形** です。Rust では、値はスコープを出れば黙って drop されますが、素の Rattle では、自分で定義した型は `#[derive(Drop)]` を付けない限り、**捨てるとエラー** になります（必ずどこかで使い切る必要がある）。

## 3.3 構造体とメソッド

[`e03_structs.rs`](../rust/examples/e03_structs.rs) です。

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

- `struct 名前 { フィールド: 型, ... }` で構造体を定義します。値は `Point { x: 3, y: -4 }` で作り、`p.x` でフィールドを読みます。`Point { x, y }` は `Point { x: x, y: y }` の省略形です。
- `impl 型 { ... }` の中に、その型の関数（メソッド）を書きます。
- 最初の引数が `&self` なら読むだけ、`&mut self` なら書き換えるメソッドです。呼ぶときは `p.manhattan()` と書きます。`self` を取らない関数は `Point::new(...)` と呼びます。
- `#[derive(...)]` は **属性** で、よく使う機能（ここでは表示 `Debug`、複製 `Clone` と `Copy`）を自動で実装させます。

> **Rattle では**：
> - `#[derive(Drop)]` が新しく必要になります（3.2 の線形型を参照）。第 15 章の例は次のとおりです。
>
>   ```rattle
>   #[derive(Drop)]
>   #[total]
>   pub struct Tally {
>       count: u8,
>   }
>   ```
>
> - 構造体には **ゴーストフィールド**（証明の中にだけ存在するフィールド）で不変条件を持たせられます。また **モデル**（契約の中でその型を何として見るか）を決められます。
>
>   ```rattle
>   #[derive(Drop)]
>   pub struct Even {
>       n: u8,
>       ghost even: { n % 2 ≡ 0 },   // 「n は偶数」という不変条件
>   }
>   ```
>
> - `self.x += dx` は、素の Rattle では「オーバーフローしない」ことの証明が要ります。

## 3.4 列挙型と match

[`e03_enums.rs`](../rust/examples/e03_enums.rs) です。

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

- `enum` は「いくつかの形のうちどれか 1 つ」を表す型です。`Shape` の値は、`Shape::Circle(2)` か `Shape::Rect(3, 4)` のどちらかです。各形（**バリアント**）は、中にデータを持てます。
- `match 値 { パターン => 式, ... }` は、値の形で場合分けします。`Shape::Circle(r)` というパターンは、「`Circle` なら、中身を `r` と呼ぶ」という意味です。
- **すべての場合を書かないとコンパイルエラー** になります。

> **Rattle では**：`match` は同じです。証明の中では、`match` や `if` がどちらに進んだかが「分岐」として渡され、場合ごとに証明します（第 13 章の `elim known.if-x-y.branch [ inl way ↦ ... | inr way ↦ ... ]`）。AnTT にも、`enum` に当たる `data` と、`match` に当たる場合分けがあります（第 9 章）。

## 3.5 Option：値が「ない」かもしれない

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

`Option<usize>` は、標準ライブラリにある次のような列挙型です（`T` は中身の型で、第 4 章のジェネリクスです）。

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Rust には `null` がありません。「見つからないかもしれない」ことを型で表し、使う側に必ず場合分けさせます。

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

`if let パターン = 値 { ... } else { ... }` は、1 つの形だけを取り出したいときの短い書き方です。

## 3.6 Result と `?`：失敗するかもしれない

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

`Result<T, E>` は「成功なら `Ok(T)`、失敗なら `Err(E)`」という列挙型です。`?` を付けると、失敗をそのまま呼び出し元へ返せます。

> **Rattle では**：
> - `Option` と `Result` はそのまま使えます。契約の中では `Some i`、`None`、`Ok v`、`Err e` と、括弧なしで書きます。たとえば `find` の契約は次のとおりです（第 14 章）。
>
>   ```rattle
>   ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
>   ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
>   ```
>
>   読み方は、「どの `i` についても、結果が `Some i` なら、`i` 番目は `key`」「結果が `None` なら、どの `i` 番目も `key` ではない」です。`→` は「ならば」です。これを読めるようになるのが第 7 章の目標です。
> - `items[i]` は、素の Rattle では「`i` が範囲内」の証明が要ります。`while i < items.len()` の条件がその根拠になります。
> - `a / b` は「`b` が 0 でない」の証明が要ります。`if b == 0` で分けているので、`else` の側ではそれが分かっています。

## やってみよう

1. `e03_ownership.rs` で、コメントになっている `println!("{s1}");` を有効にしてコンパイルし、エラーを読みましょう（`value borrowed here after move`）。
2. `area3` の `match` から `Shape::Rect(w, h) => w * h,` を消すとどうなるでしょう（`non-exhaustive patterns`）。
3. `Shape` に `Square(u32)` を足して、`area3` を直しましょう。
