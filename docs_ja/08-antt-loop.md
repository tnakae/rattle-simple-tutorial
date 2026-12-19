# 第 8 章 AnTT の検査ループ

> English version → [Chapter 8 The AnTT check loop](../docs/08-antt-loop.md)

第 7 章で AnTT の読み方を学びました。この章では、実際に検査器 `antt` を動かし、書いたものが受理されるか、どこが誤っているかを確かめる手順を覚えます。

思い出しておくことは 2 つです。

- **命題は型、証明はその型の値**。`2 + 2 ≡ 4` は型で、その証明 `refl` はこの型の値です（第 7 章 7.9）。
- **タクティクのスクリプトはない**。`omega` や `grind` も、証明が来るべき場所に置く「項」の一種です。

この章からは、付属の [`antt/`](../antt) プロジェクトを使います。第 7 章の `Reading.antt` も、ここで説明する方法で検査できます。

Rust と対応させると、次のようになります。

| Rust（Cargo） | AnTT |
|---|---|
| `Cargo.toml` | `antt-project.json` |
| クレート | ライブラリ（`"name"` で名前を付ける） |
| `src/lib.rs` | `src/Lib.antt`（ルートモジュール） |
| `mod foo;` | `pub mod Foo` |
| `use crate::foo::bar;` | `from tutorial.Foo use bar` |
| 依存クレート | `"mounts"` に書くライブラリ（`std` と `native`） |
| `cargo check` | `antt check src` |

## 8.1 プロジェクトを作る

```
antt/
├── antt-project.json
└── src/
    ├── Lib.antt        # ルートモジュール
    └── Hello.antt
```

`antt-project.json` には、標準ライブラリ（`std`）と自然数のネイティブ実装（`native`）の場所を書きます。パスは、Rattle のリポジトリが `../rattle` にある前提です。`omega` と `grind` を使うには `"native-extensions": ["nat"]` が要ります。

```json
{"name": "tutorial", "mounts": {"std": "../../rattle/antt/lib", "native": "../../rattle/antt/lib/native"}, "native-extensions": ["nat"]}
```

ファイルがモジュールになるのは、親モジュールが `mod` で名指ししたときだけです。`src/Lib.antt` に次の行を書きます。

```antt
pub mod Hello
```

## 8.2 写経：最初の定義と証明

`src/Hello.antt`:

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from std.Path use refl, ◌≡◌

double : ℕ → ℕ
double n = n + n

double-two : double 2 ≡ 4
unfolding double
double-two = refl

answer : ℕ
answer = double 21
```

各部分の意味は次のとおりです。

- `from M use a, b`：モジュール `M` から名前を取り込みます。**AnTT のファイルは何も自動では取り込みません。** `ℕ` も `≡` も、自分で `use` します。
- `◌+◌`：二項演算子 `+` の名前です（Agda の `_+_`）。`◌` は引数の入る場所を表します。
- `double : ℕ → ℕ` が型シグネチャで、その下の `double n = n + n` が定義（節）です。
- `double-two : double 2 ≡ 4` は「`double 2` と `4` は等しい」という命題で、その証明が `refl`（両辺が計算すると一致する）です。
- `unfolding double`：**AnTT の定義は、既定では利用者から中身が見えません。** この行を書くと、その証明の中に限って `double` を展開できます。

名前に `-` を含められる（`double-two` は 1 つの名前）ことに注意してください。そのため `a+b` は 1 つの名前と読まれます。演算子の前後には必ず空白を入れます。

## 8.3 検査する

```sh
cd antt                  # このチュートリアルの antt/
antt check src                      # 仕上げ: 穴もエラーもなければ exit 0
antt check --allow-holes src/Hello.antt   # 作業中: 1 ファイルのゴールとエラー
antt nf src/Hello.antt answer       # 定義を計算する → 42
antt type src/Hello.antt double     # 型を表示する → ℕ → ℕ
```

終了ステータスは、0 が受理、1 が拒否、2 が呼び出し方の誤り、3 が上限に達した、です。

## 8.4 エラーを読む

`unfolding double` の行を消して検査すると、次のように拒否されます。

```
src/Hello.antt:8:14: TypeMismatch: in `double-two`: write the line `unfolding double` under the signature, as its one such line: a trial run with it got past this refusal
  `double` does not unfold here: ...
  expected type `double 2 ≡ 4`, but this has type `double 2 ≡ double 2`
```

AnTT のエラーは、**最初の一文に直し方が書いてあることが多い** ので、まずそこを読みます。この例では、「シグネチャの下に `unfolding double` と書け。その行を足して試したら通った」と言っています。

もう一つよくあるのが、取り込み忘れです。`refl` を `use` し忘れると `ConstructorOfWrongType` が出て、「`≡` のあるモジュールから `refl` を取り込め」と教えてくれます。

## 8.5 穴 `?` で対話的に証明を書く

AnTT には `sorry` がありません。代わりに **穴** `?`（または名前付きの `?name`）を書き、`--allow-holes` で検査します。すると、その場所で何を証明すべきか（ゴール）と、使える変数（文脈）が表示されます。

第 9 章で定義する `sum`（リストの総和）について、穴だけの証明を書いてみます。第 9 章の `Basics.antt` を写経した後で `src/Holes.antt` を作り、`Lib.antt` に `pub mod Holes` を足してください（試し終えたら、両方とも消しておきます）。

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from std.List use List, [], ◌++◌, ◌∷◌
from std.Path use ◌≡◌
from tutorial.Basics use sum

sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
sum-append [] ys = ?base
sum-append (x ∷ xs) ys = ?step
```

```
src/Holes.antt:8:20: goal ?base in `sum-append`
    ys : List ℕ
    unfolding sum
  ⊢ sum ([] ++ ys) ≡ sum [] + sum ys  (computed: sum ys ≡ 0 + sum ys)  ...
src/Holes.antt:9:26: goal ?step in `sum-append`
    x : ℕ
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ sum (x ∷ xs ++ ys) ≡ sum (x ∷ xs) + sum ys  (computed: x + sum (xs ++ ys) ≡ x + sum xs + sum ys)  ...
```

`⊢` の右がゴール、上の行が文脈です。`(computed: ...)` は、定義を計算して簡単にした後の形です。`?step` のゴールは、帰納法の仮定 `sum (xs ++ ys) ≡ sum xs + sum ys` があれば両辺に `x +` を付けるだけで示せる、と読めます。続きは第 10・11 章で埋めます。

作業の流れをまとめます。

1. シグネチャを書き、本体を `?` にする
2. 検査して、`⊢` の後のゴールを読む
3. 外側から少しずつ埋め、まだ分からないところには名前付きの穴を残す
4. 最後に `antt check src` が exit 0 になれば完成

## やってみよう

1. `double-two` の `4` を `5` に変えると、どんなエラーになるでしょう。
2. `from std.Path use refl, ◌≡◌` から `refl` を消して、エラーの一文目を読んでみましょう。
