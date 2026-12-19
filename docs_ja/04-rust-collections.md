# 第 4 章 Rust 入門 3：Vec・スライス・トレイト・ジェネリクス・クロージャ

> English version → [Chapter 4 Rust basics 3: Vec, slices, traits, generics and closures](../docs/04-rust-collections.md)

この章で Rust 入門は終わりです。並び（`Vec` とスライス）、型に共通の操作（トレイト）、型を引数にとるコード（ジェネリクス）、無名関数（クロージャ）を学びます。

```sh
cd rust
cargo run --example e04_collections
cargo run --example e04_traits
cargo run --example e04_closures
```

## 4.1 Vec・配列・スライス

[`e04_collections.rs`](../rust/examples/e04_collections.rs) の `main` です。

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

| 型 | 中身 | 例 |
|---|---|---|
| `Vec<T>` | 伸び縮みする列（持ち主になる） | `Vec::new()`, `vec![1, 2, 3]` |
| `[T; N]` | 長さ `N` が固定の配列 | `[3, 9, 1, 12, 7]` |
| `&[T]` | 列の一部または全部を **借りた** もの（スライス） | `&v`, `&readings[0..3]` |

`<u32>` の部分は「要素の型」を表す **型引数** です（4.3 のジェネリクス）。`v[0]` は添字で要素を読み、範囲外なら panic します。`v.pop()` は列が空かもしれないので、`Option` を返します。

関数の引数には、ふつう `&[T]`（スライス）を使います。`Vec` も配列も渡せるからです。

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

`for &x in readings` は、列の各要素を（借用として）順に取り出し、`&x` というパターンで中身の値を `x` に取り出します。

```
numbers above 5: 3
only those below 5: [3, 1]
slice of the first 3: [3, 9, 1]
```

文字列にも、持ち主になる `String` と、借りた `&str` があります。

```rust
let mut s = String::from("Rat");
s.push_str("tle");
let view: &str = &s;
println!("{view} is {} bytes", view.len());
```

> **Rattle では**：
> - `count_above` と `small` は、第 14 章で **そのまま証明する** 関数です（契約を付ける）。
>
>   ```rattle
>   #[total]
>   fn count_above(readings: &[u32], limit: u32) -> usize
>       ensures { result ≡ specs.above limit readings.now }
>   ```
>
> - 契約の中では、`Vec<T>`・配列・スライスはすべて **リスト `List T`** として見えます。`readings.now` は「借りている列の中身」です。`v[i]` は `get_elem? v i ≡ Some 値`、`v.len()` は `length v` と書きます。
> - `for x in` のループでは、証明の中で **まだ処理していない残りの列** が `x-iterator` という名前で使えます。「処理済みの分 + 残り = 全体」という不変条件が自然に書けるので、**スライスを `for` で回すループが最も証明しやすい形** です。
> - `v[i]` は、素の Rattle では「`i < 長さ`」の証明が要ります。
> - `String` と `&str` は、契約の中ではバイトの列として見えます。

## 4.2 トレイト：型に共通の操作

[`e04_traits.rs`](../rust/examples/e04_traits.rs) です。この例は第 15 章で読む `rattle/tests/programs/separate` を、Rust だけで動くように縮めたものです。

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

- `trait 名前 { fn ...; }` は「この名前の操作を持つ」という約束で、本体のない関数の宣言を並べます。Java のインターフェースに近いものです。
- `impl トレイト for 型 { ... }` で、その型についての実装を書きます。

## 4.3 ジェネリクス：型を引数にとる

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

- `Pair<T>` の `T` は **型引数** です。`Pair<Tally>` なら「`Tally` が 2 つ」、`Pair<Pair<Tally>>` なら「`Pair<Tally>` が 2 つ」になります。
- `fn best<T: Score>(...)` は「`Score` を実装したどんな型 `T` についても使える関数」です。`T: Score` を **トレイト境界** と言います。
- `impl<T: Score> Score for Pair<T>` は「中身が `Score` なら、`Pair` も `Score`」という実装です。

```
best = 41
score of the nested Pair = 41
```

> **Rattle では**：
> - トレイトに **ゴーストメンバー** を持たせ、メソッドの契約をそれで書きます。実装（`impl`）の側では契約を足せないので、契約はトレイトに書きます。
>
>   ```rattle
>   pub trait Score {
>       ghost value: { Self → ℕ };          // 証明の中だけの「値」
>
>       fn score(&self) -> u8
>           ensures { result ≡ value self.now };
>   }
>   ```
>
> - 型引数も既定で線形です。ジェネリックなコードで `T` の値を捨てるなら、`T: Drop` という境界が要ります。
> - ジェネリックな関数は、どの `T` についても **1 回だけ** 証明されます。

## 4.4 クロージャとイテレータ

[`e04_closures.rs`](../rust/examples/e04_closures.rs) です。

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

- `|n: u32| n * 2` は「`n` を受け取って `n * 2` を返す関数」です。名前のない関数で、変数に入れたり引数として渡したりできます。
- `F: Fn(u32) -> u32` は「`u32` を受け取って `u32` を返す、呼び出せるもの」という境界です。

イテレータのメソッドをつなげると、ループを書かずに列を加工できます。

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

| メソッド | 意味 |
|---|---|
| `.iter()` | 要素を順に借りて取り出す |
| `.map(f)` | 各要素に `f` を適用する |
| `.filter(f)` | `f` が真になる要素だけ残す |
| `.collect()` | 結果を `Vec` などにまとめる |
| `.sum()` | 合計する |

> **Rattle では**：
> - Rust 方言（第 5 章）なら、こうしたイテレータの連鎖も安全性は自動で証明されます。
> - ただし、**結果について証明する** のは難しくなります。ライブラリのイテレータの多くに、まだ機能的な契約がないからです。証明したいコードでは、イテレータの連鎖より `for` ループを使います（4.1 の `small` は、`filter` + `collect` を `for` で書き直したものです）。
> - Rattle の契約の中（AnTT）にも無名関数があり、`λ n. n * 2` と書きます（`|n| n * 2` に当たる）。

## 4.5 ここまでで読めるようになったもの

第 5 章で写経する `rpn`（逆ポーランド記法の電卓）には、この 3 章で学んだものがほぼすべて出てきます。

| 書き方 | 章 |
|---|---|
| `let mut stack = Vec::new();`、`stack.push(n)`、`stack.pop()` | 2.2, 4.1 |
| `enum Token { Number(i64), Plus, ... }` と `match token { ... }` | 3.4 |
| `fn evaluate(tokens: &[Token]) -> Result<i64, String>` | 3.6, 4.1 |
| `for &token in tokens` | 4.1 |
| `let (Some(right), Some(left)) = (stack.pop(), stack.pop()) else { ... };` | 3.5（`else` は「パターンに合わなければ」） |
| `.map(\|word\| match word { ... }).collect()` | 4.4 |
| `#[derive(Debug, Clone, Copy, PartialEq)]` | 3.3 |

## やってみよう

1. `small` を、`for` を使わずに `items.iter().filter(...).cloned().collect()` で書き直しましょう。
2. `Pair<T>` に `fn swap(self) -> Pair<T>`（左右を入れ替える）を足しましょう。`self` を値で受け取るので、`self.left` と `self.right` をムーブして新しい `Pair` を作れます。
3. `apply_twice(shift, 1)` の結果を予想してから実行しましょう。
