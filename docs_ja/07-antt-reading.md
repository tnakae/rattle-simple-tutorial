# 第 7 章 AnTT の読み方：記号・型・関数

> English version → [Chapter 7 Reading AnTT: symbols, types and functions](../docs/07-antt-reading.md)

ここから第 12 章までは、Rattle を離れて AnTT だけを学びます。AnTT は **証明検査器**（書いた証明が正しいかを機械が確かめる道具）で、Rattle の契約（`requires { ... }` や `ensures { ... }` の中身）と、`specs/`・`proofs/` の中身はすべて AnTT で書きます。

この章は、AnTT のコードを **声に出して読める** ようになるための章です。証明はまだ書きません。Rust と比べながら、記号と型の読み方を覚えます。例は [`antt/src/Reading.antt`](../antt/src/Reading.antt) にあり、検査済みです。

## 7.1 記号の一覧と入力

AnTT はたくさんの Unicode 記号を使い、ASCII の代わりの書き方はありません。最初に、この表を手元に置いてください。

| 記号 | 読み方 | 意味 | Rust で近いもの |
|---|---|---|---|
| `→` | ならば／から | 関数の型、「ならば」 | `fn(A) -> B` の `->` |
| `λ x. e` | ラムダ | 無名関数 | `\|x\| e` |
| `≡` | 等しい | 等式（命題） | `==`（ただし値ではなく命題） |
| `≢` | 等しくない | 等しくない（命題） | `!=` |
| `ℕ` | エヌ | 自然数 0, 1, 2, … | `u32` などの符号なし整数 |
| `ℤ` | ゼット | 整数 | `i32` など |
| `×` | かつ／組 | 「かつ」、組（タプル） | `(A, B)` |
| `⊎` | または | 「または」 | `enum Either { Left(A), Right(B) }` |
| `⊥` | 偽 | 決して成り立たない命題 | — |
| `¬` | でない | 否定 | `!` |
| `∷` | コンス | リストの先頭に付ける | — |
| `↦` | ならば（場合分けで） | 場合分けの各場合 | `match` の `=>` |
| `◌` | （引数の場所） | 演算子の名前の中で引数の位置を表す | — |
| `ℓ`, `𝓁` | レベル | 宇宙レベル（7.8） | — |
| `⦃ ⦄` | — | インスタンス引数 | — |

**入力のしかた**：Rattle のリポジトリには、記号を入力する仕組みは付いていません。次のどれかを使ってください。

- VS Code に Lean 4 の拡張機能を入れると、`\to` → `→`、`\lam` → `λ`、`\equiv` → `≡`、`\N` → `ℕ`、`\times` → `×`、`\uplus` → `⊎`、`\mapsto` → `↦`、`\ell` → `ℓ`、`\bot` → `⊥`、`\neg` → `¬`、`\le` → `≤`、`\ne` → `≠` のように入力できます（AnTT のファイルでも使えます）。
- `◌` や `𝓁` のように入力しにくい記号は、この表からコピーするか、エディタのスニペットに登録します。

## 7.2 関数の型と定義

Rust の関数と並べます。

```rust
fn add(a: u32, b: u32) -> u32 {
    a + b
}
```

```antt
add : ℕ → ℕ → ℕ
add a b = a + b
```

AnTT では、**型（シグネチャ）と定義を別の行に** 書きます。

- 1 行目 `add : ℕ → ℕ → ℕ` は「`add` は、自然数を 2 つ受け取って自然数を返す」と読みます。`:` は「の型は」です。
- 2 行目 `add a b = a + b` は「`add` に `a` と `b` を渡すと `a + b`」という定義です。この 1 行を **節**（clause）と呼びます。

`ℕ → ℕ → ℕ` の読み方には少しコツがあります。最後の `ℕ` が戻り値で、それより前が引数です。

## 7.3 関数の適用：括弧もカンマも要らない

```antt
seven : ℕ
seven = add 3 4

nested : ℕ
nested = add (add 1 2) (add 3 4)
```

| Rust | AnTT |
|---|---|
| `add(3, 4)` | `add 3 4` |
| `add(add(1, 2), add(3, 4))` | `add (add 1 2) (add 3 4)` |
| `f(g(x))` | `f (g x)` |

**関数と引数を空白で並べるだけ** です。括弧は「ここまでが 1 つのまとまり」を表すためだけに使います。`add(3, 4)` と Rust のように書くと、`(3, 4)` が「組」と読まれて、次のエラーになります。

```
ExpectedRecord: a tuple is checked against `ℕ`, which is not a `×` type (in `seven`)
```

もう一つの落とし穴は空白です。AnTT では名前に `+` や `-` を含められるので、`a+b` は「`a+b` という名前」と読まれます。

```
Scope: `a+b` is not in scope: it was read as one name; if the `+` in it belongs to the operator in scope, write `a + b` (in `add`)
```

**演算子の前後には、必ず空白を入れてください。** 逆に、`sum-append` や `double-two` のように、`-` を含む名前がよく使われます。

## 7.4 部分適用：引数を一部だけ渡す

```antt
add-ten : ℕ → ℕ
add-ten = add 10
```

`add` に引数を 1 つだけ渡すと、「残りの 1 つを待つ関数」になります。`add-ten 5` は `15` です。これが `ℕ → ℕ → ℕ` を「`ℕ → (ℕ → ℕ)`」と読める理由です（**カリー化**）。

## 7.5 無名関数 λ

```antt
double : ℕ → ℕ
double = λ n. n * 2

twice : (ℕ → ℕ) → ℕ → ℕ
twice f x = f (f x)

forty-two : ℕ
forty-two = twice double 10 + 2
```

- `λ n. n * 2` は Rust の `|n| n * 2` です。`.` までが引数です。
- `twice` の型 `(ℕ → ℕ) → ℕ → ℕ` は「関数 1 つと自然数 1 つを受け取る」と読みます。括弧の中の `ℕ → ℕ` が、1 つ目の引数の型です。
- `twice double 10 + 2` は `(twice double 10) + 2` で、`double (double 10) + 2 = 42` です。**関数の適用は、どの演算子よりも強く結びつきます。**

## 7.6 引数に名前を付けた型

```antt
add' : (a b : ℕ) → ℕ
add' a b = a + b
```

`(a b : ℕ) → ℕ` は `ℕ → ℕ → ℕ` と同じ意味です。違いは、引数に名前が付いていて、**その名前を後ろの型の中で使える** ことです。これが 7.9 の「命題」で効いてきます。

## 7.7 暗黙の引数 `{ }`

```antt
first {ℓ} : {A : Type ℓ} → A → A → A
first a b = a

first-of-bools : Bool
first-of-bools = first true false
```

Rust のジェネリクス `fn first<T>(a: T, b: T) -> T` に当たります。

- `{A : Type ℓ}` は「型 `A` を受け取る。ただし呼ぶ側は書かなくてよい（推論される）」という **暗黙の引数** です。`first true false` と呼べば、`A` が `Bool` だと推論されます。
- `Type ℓ` は「型の集まり」です（7.8）。`A : Type ℓ` で「`A` は型である」と読みます。
- 名前のすぐ後の `{ℓ}` は **レベル** の引数です（7.8）。

## 7.8 型の型：`Type 0` とレベル

AnTT では型も値の一種で、型にも型があります。`ℕ : Type 0`、`Bool : Type 0` のように、普通の型の型は `Type 0` です。`Type 0` 自身は `Type 1` に属します。この 0, 1, … を **レベル** と言います。

最初のうちは、次の 2 つを覚えておけば十分です。

- 自分で作る普通の型や命題は `Type 0`。
- 型を引数にとる汎用の定義には、`first {ℓ} : {A : Type ℓ} → ...` のように、名前の後に `{ℓ}` を付けて、どのレベルでも使えるようにする。

Rattle の証明に出てくる `{𝓁}` も同じ意味のレベル引数で、「受け取ってそのまま渡す」だけです（第 13 章）。

## 7.9 命題も型

ここが AnTT（と、Lean などの証明支援系）の核心です。

```antt
add-zero : (n : ℕ) → n + 0 ≡ n
add-zero n = omega

lt-le : (a b : ℕ) → a < b → a ≤ b
lt-le a b h = omega
```

- `n + 0 ≡ n` は **命題**（正しいかもしれない主張）で、AnTT では **型** として扱います。
- その型を持つ **値** が、その命題の **証明** です。
- `(n : ℕ) → n + 0 ≡ n` は「どの自然数 `n` についても `n + 0 ≡ n`」と読みます。7.6 の「名前付きの引数」を使い、後ろの型が `n` に依存しています。
- 証明 `add-zero` は、`n` を受け取って `n + 0 ≡ n` の証明を返す **関数** です。ここでは `omega`（算術を自動で解くタクティク、第 11 章）にその証明を作らせています。
- `a < b → a ≤ b` の `→` は「ならば」です。「`a < b` の証明 `h` を受け取って、`a ≤ b` の証明を返す関数」と読みます。

| 論理の言葉 | AnTT の型 | その証明（値）とは |
|---|---|---|
| すべての `x` について `P x` | `(x : A) → P x` | `x` を受け取って `P x` の証明を返す関数 |
| `P` ならば `Q` | `P → Q` | `P` の証明を受け取って `Q` の証明を返す関数 |
| `P` かつ `Q` | `P × Q` | 証明の組 `(p, q)` |
| `P` または `Q` | `P ⊎ Q` | `inl p` か `inr q` |
| ある `x` があって `P x` | `(x : A) × P x` | 組 `(x の値, P x の証明)` |
| `a` と `b` は等しい | `a ≡ b` | 計算で一致するなら `refl` |
| 偽 | `⊥` | （存在しない） |

Rattle の契約も、この読み方そのままです。第 3 章で見た `find` の契約を読んでみましょう。

```rattle
ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
```

「`result ≡ None` **ならば**、**どの** 自然数 `i` についても、`items` の `i` 番目は `Some key` **ではない**」。つまり「見つからなかったと答えたなら、本当にどこにもない」です。

## 7.10 計算して確かめる

```antt
check-seven : seven ≡ 7
unfolding seven add
check-seven = refl

check-forty-two : forty-two ≡ 42
unfolding forty-two twice double
check-forty-two = refl
```

`refl` は「両辺を計算すると同じになる」という証明です。AnTT の定義は、既定では **中身が見えない** ので、計算に使う定義を `unfolding` の行に並べます（第 8 章で詳しく説明します）。

## 7.11 Lean 4 との比較

AnTT は Lean 4 と考え方の多くを共有しています。依存型の上で、証明を項として書き、帰納型と帰納法を使います。`omega`・`simp`・`grind` というタクティクの名前も Lean と同じです。一方で、**構文は Agda に近く**、核は立方型理論（cubical type theory）です。Lean を知っている人は、次の違いに注意してください。

### 同じ例を並べる

上が Lean 4、下が AnTT です。Lean 側は [`lean/Compare.lean`](../lean/Compare.lean) にあり、Lean 4.37.1 で検査済みです（`lean Compare.lean`。Lean は [elan](https://github.com/leanprover/elan) で入れられます）。AnTT 側はこのチュートリアルの `antt/src/` にあります。

**関数**

```lean
def add (a b : Nat) : Nat := a + b
def double : Nat → Nat := fun n => n * 2
```

```antt
add : ℕ → ℕ → ℕ
add a b = a + b

double : ℕ → ℕ
double = λ n. n * 2
```

**再帰関数**

```lean
def sum : List Nat → Nat
  | [] => 0
  | x :: rest => x + sum rest
```

```antt
unfoldable pub sum : List ℕ → ℕ
sum [] = 0
sum (x ∷ rest) = x + sum rest
```

**帰納法による証明**

```lean
theorem sum_append (xs ys : List Nat) : sum (xs ++ ys) = sum xs + sum ys := by
  induction xs with
  | nil => simp [sum]
  | cons x xs ih => simp [sum, ih, Nat.add_assoc]
```

```antt
sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
sum-append [] ys = omega
sum-append (x ∷ xs) ys = omega (sum-append xs ys)
```

Lean では `by induction` で帰納法を始めますが、AnTT には `by` も `induction` もありません。**場合ごとに節を書き、再帰呼び出し `sum-append xs ys` を帰納法の仮定として使います。** Lean でも、同じ書き方（再帰で定理を書く）はできます（`Compare.lean` の `sum_append'`）。

**if と場合分け**

```lean
def larger (x y : Nat) : Nat := if x < y then y else x

theorem larger_comm (a b : Nat) : larger a b = larger b a := by
  unfold larger
  split <;> split <;> omega
```

```antt
abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x

larger-comm : (a b : ℕ) → larger a b ≡ larger b a
larger-comm a b = grind_qf
```

**存在**

```lean
def IsEven (n : Nat) : Prop := ∃ k, n = k + k
example : IsEven 6 := ⟨3, rfl⟩
```

```antt
abbrev pub IsEven : ℕ → Type 0
IsEven n = (k : ℕ) × (n ≡ k + k)

six-is-even : IsEven 6
six-is-even = (3, refl)
```

### 対応表

| Lean 4 | AnTT | 注意 |
|---|---|---|
| `def f (a b : Nat) : Nat := e` | `f : ℕ → ℕ → ℕ` と `f a b = e` の 2 行 | 型と定義を分ける |
| `fun x => e` | `λ x. e` | |
| `Nat` | `ℕ`（`Prim.Native.Nat` から取り込む） | 何も自動では取り込まれない |
| `theorem` / `example` | ただの名前付きの定義 | `example` はない。必ず名前を付ける |
| `by tac` | なし。タクティクは項としてその場に書く：`omega`, `grind`, `simp L t` | タクティクの「スクリプト」はない |
| `induction x with ...` | 節で場合分けし、再帰呼び出しを仮定として使う | タクティクは帰納法をしない |
| `Prop` | `Type 0` | `Prop` はない |
| `a = b` | `a ≡ b` | 等式は「パス」（立方型理論） |
| `rfl` | `refl`（`std.Path` から取り込む） | |
| `Eq.symm h`, `h₁.trans h₂`, `congrArg f h` | `sym h`, `h₁ ∙ h₂`, `ap f h` | |
| `∧`, `∨`, `∃ x, P x`, `True`, `False` | `×`, `⊎`, `(x : A) × P x`, `Unit {0}`, `⊥` | `×` は平ら：`A × B × C` は 3 つ組 |
| `⟨a, b⟩`, `h.1`, `h.2` | `(a, b)`, `h.0`, `h.1` | 添字は 0 から |
| `match x with \| ...` | 節、または `elim x [ p ↦ a \| q ↦ b ]` | |
| `if c then a else b` | `cond c a b` | |
| パターン `n + 1` | `suc n` | パターンに `n + 1` や `0` は書けない（`zero`） |
| `unfold f`、`simp [f]` | シグネチャの下の行 `unfolding f` | **定義は既定で中身が見えない** |
| `@[reducible] def` | `abbrev` | |
| `import M` / `open M` | `from M use a, b` | 名前を一つずつ取り込む |
| `_+_` 形式の演算子名 | `◌+◌` | |
| `sorry` | `?`（穴）。`antt check --allow-holes` で検査 | |
| `#check`, `#eval` | `antt type FILE NAME`, `antt nf FILE NAME` | |
| `termination_by` | なし。構造的再帰のみ（燃料を使う） | 第 17 章の `climb` を参照 |

もっと細かい対応は、[`skills/antt/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/antt/SKILL.md#habits-to-drop) の「Habits to drop」と、[`antt/docs/primer.md`](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md) の §1 にあります。

## やってみよう

1. `Reading.antt` の `add a b = a + b` を `add a b = a+b` に変えて、7.3 のエラーが出ることを確かめましょう。
2. `twice add-ten 1` の値を予想し、`total : ℕ` と `total = twice add-ten 1` を足して `antt nf src/Reading.antt total` で確かめましょう。
3. `(a b c : ℕ) → a ≤ b → b ≤ c → a ≤ c` を声に出して読み、`omega` で証明しましょう。
