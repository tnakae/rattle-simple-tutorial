# 第 10 章 等式と帰納法

> English version → [Chapter 10 Equality and induction](../docs/10-antt-proofs.md)

この章のコードは [`antt/src/Proofs.antt`](../antt/src/Proofs.antt) にあります（検査済み）。第 9 章の `Basics` から定義を取り込みます。

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from native.Nat use add_assoc, zero-add
from std.List use List, [], ◌++◌, ◌∷◌
from std.Path use ap, refl, sym, ◌∙◌, ◌≡◌
from tutorial.Basics use Tree, leaf, mirror, node, size, sum
```

同じライブラリの別モジュールは、ライブラリ名から始めて `tutorial.Basics` と書きます。

## 10.1 命題は型、証明は値

```antt
two-plus-two : 2 + 2 ≡ 4
two-plus-two = refl
```

`a ≡ b` は「`a` と `b` は等しい」という命題（型）です。`refl` は、両辺を計算して同じになるときの証明です。

全称命題「すべての `n` について……」は、関数の型 `(n : ℕ) → ...` で書きます。それを証明するのは、`n` を受け取って証明を返す関数です。

| 論理 | AnTT |
|---|---|
| ∀ x. P x | `(x : A) → P x` |
| P ならば Q | `P → Q` |
| P かつ Q | `P × Q` |
| P または Q | `P ⊎ Q` |
| ∃ x. P x | `(x : A) × P x` |
| 偽 | `⊥` |
| P でない | `¬ P`（`P → ⊥`） |
| a ≠ b | `a ≢ b` |

## 10.2 等式の道具：sym・∙・ap

```antt
flip {ℓ} : {A : Type ℓ} {a b : A} → a ≡ b → b ≡ a
flip p = sym p

chain {ℓ} : {A : Type ℓ} {a b c : A} → a ≡ b → b ≡ c → a ≡ c
chain p q = p ∙ q

through : (f : ℕ → ℕ) (a b : ℕ) → a ≡ b → f a ≡ f b
through f a b p = ap f p
```

| 道具 | 意味 | Lean での名前 |
|---|---|---|
| `sym p` | 向きを反転する | `symm` |
| `p ∙ q` | つなぐ（推移律） | `trans` |
| `ap f p` | 両辺に `f` を適用する | `congrArg` |

## 10.3 帰納法は再帰関数：一手ずつ組み立てる

AnTT には `induction` というタクティクがありません。**帰納法による証明は、節で場合分けする再帰関数として書きます。** 再帰呼び出しが帰納法の仮定です。

ここでは、第 8 章で穴を開けた `sum-append`（「つないだリストの和は、和の和」）を、**検査器と対話しながら一手ずつ** 組み立てます。各手順で、本当に表示される出力を載せます。手元でも同じ順に打ち込み、出力を見比べてください。

ファイルの頭はこうです（`src/Walk.antt` として作り、`Lib.antt` に `pub mod Walk` を足す）。

```antt
from Prim.Native.Nat use ℕ, ◌+◌
from native.Nat use add_assoc, zero-add
from std.List use List, [], ◌++◌, ◌∷◌
from std.Path use ap, sym, ◌∙◌, ◌≡◌
from tutorial.Basics use sum

sum-append : (xs ys : List ℕ) → sum (xs ++ ys) ≡ sum xs + sum ys
unfolding sum
```

### 手順 1：全体を穴にする

```antt
sum-append xs ys = ?whole
```

```
$ antt check --allow-holes src/Walk.antt
src/Walk.antt:9:20: goal ?whole in `sum-append`
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ sum (xs ++ ys) ≡ sum xs + sum ys  (`xs ++ ys` computes no further: `◌++◌` matches on `xs`; `sum xs` computes no further: `sum` matches on `xs`)
```

読み方：

- `⊢` の上が **使えるもの**（文脈）：`xs` と `ys` という 2 つのリスト。
- `⊢` の右が **証明すべきもの**（ゴール）。
- 括弧の中のヒントが大事です。「`xs ++ ys` はこれ以上計算できない。`++` は `xs` で場合分けするから」「`sum xs` もこれ以上計算できない。`sum` は `xs` で場合分けするから」。つまり、**`xs` で場合分けすれば計算が進む** と教えてくれています。

### 手順 2：`xs` で場合分けする

ヒントに従い、`xs` が空 `[]` の場合と、`x ∷ xs`（先頭 `x` と残り `xs`）の場合に分けます。節を 2 つ書き、どちらも穴にします。

```antt
sum-append [] ys = ?base
sum-append (x ∷ xs) ys = ?step
```

```
src/Walk.antt:9:20: goal ?base in `sum-append`
    ys : List ℕ
    unfolding sum
  ⊢ sum ([] ++ ys) ≡ sum [] + sum ys  (computed: sum ys ≡ 0 + sum ys)  ...
src/Walk.antt:10:26: goal ?step in `sum-append`
    x : ℕ
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ sum (x ∷ xs ++ ys) ≡ sum (x ∷ xs) + sum ys  (computed: x + sum (xs ++ ys) ≡ x + sum xs + sum ys)  ...
```

`(computed: ...)` が、定義を計算した後のゴールです。

- `?base` は `sum ys ≡ 0 + sum ys` になりました。
- `?step` は `x + sum (xs ++ ys) ≡ x + sum xs + sum ys` になりました。中に `sum (xs ++ ys)` があり、これは **帰納法の仮定** `sum-append xs ys : sum (xs ++ ys) ≡ sum xs + sum ys` の左辺そのものです。

### 手順 3：空の場合を埋める

`sum ys ≡ 0 + sum ys` は、「`0 + n ≡ n`」の左右を入れ替えたものです。ライブラリの補題を探します（第 8 章 8.3 の `antt type`）。

```
$ antt type src/Proofs.antt native.Nat.zero-add
(n : ℕ) → Prim.Native.Nat.zero + n ≡ n
```

`zero-add (sum ys)` が `0 + sum ys ≡ sum ys` の証明なので、`sym` で向きを反転します。

```antt
sum-append [] ys = sym (zero-add (sum ys))
```

### 手順 4：帰納法の仮定を使う

`?step` のゴールは `x + sum (xs ++ ys) ≡ x + sum xs + sum ys` でした。帰納法の仮定 `sum-append xs ys` の両辺に `x +` を付けると（`ap (λ s. x + s)`。10.2 の `ap`）、`x + sum (xs ++ ys) ≡ x + (sum xs + sum ys)` が得られます。これで左辺がゴールと一致したので、`∙`（つなぐ）の右側を穴にして、残りを見ます。

```antt
sum-append (x ∷ xs) ys = ap (λ s. x + s) (sum-append xs ys) ∙ ?rest
```

```
src/Walk.antt:10:63: goal ?rest in `sum-append`
    x : ℕ
    xs : List ℕ
    ys : List ℕ
    unfolding sum
  ⊢ x + (sum xs + sum ys) ≡ sum (x ∷ xs) + sum ys  (computed: x + (sum xs + sum ys) ≡ x + sum xs + sum ys)  ...
```

残りは `x + (sum xs + sum ys) ≡ x + sum xs + sum ys` で、足し算の **結合律** そのものです（`x + sum xs + sum ys` は `(x + sum xs) + sum ys` と読む）。

### 手順 5：結合律で閉じる

```
$ antt type src/Proofs.antt native.Nat.add_assoc
(n : ℕ) → (m : ℕ) → (k : ℕ) → n + m + k ≡ n + (m + k)
```

向きが逆なので `sym` を付けます。

```antt
sum-append [] ys = sym (zero-add (sum ys))
sum-append (x ∷ xs) ys = ap (λ s. x + s) (sum-append xs ys) ∙ sym (add_assoc x (sum xs) (sum ys))
```

```
src/Walk.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes
```

完成です。`antt/src/Proofs.antt` の `sum-append` と同じものになりました。確かめ終えたら、`Walk.antt` と `Lib.antt` の `pub mod Walk` は消しておきます。

### まとめ：証明の組み立て方

1. 全体を `?` にして、ゴールとヒントを読む
2. ヒントが示す変数で場合分けする（節を増やす）
3. 各場合の `(computed: ...)` を読む
4. 帰納法の仮定（自分自身の再帰呼び出し）や補題を当て、残りを `?` にしてまた読む
5. 穴がなくなるまで繰り返す

第 11 章のタクティクを使えば、手順 3〜5 は `omega (sum-append xs ys)` の一言で済みます。それでも、**ゴールを読む → 一手進める → また読む** という流れは、Rattle の証明でもまったく同じです。

## 10.4 rw：書き換えてから閉じる

```antt
mirror-mirror {ℓ} : {A : Type ℓ} (t : Tree A) → mirror (mirror t) ≡ t
unfolding mirror
mirror-mirror leaf = refl
mirror-mirror (node l x r) = rw (mirror-mirror l, mirror-mirror r) refl
```

`rw (e1, e2) t` は、ゴールを等式 `e1`、`e2` で左辺から右辺へ書き換え、残ったゴールを `t` で証明します。ここでは、2 つの帰納法の仮定で書き換えるとゴールが `node l x r ≡ node l x r` になるので、`refl` で閉じます。

## 10.5 帰納法の仮定をタクティクに渡す

```antt
size-mirror {ℓ} : {A : Type ℓ} (t : Tree A) → size (mirror t) ≡ size t
unfolding size mirror
size-mirror leaf = refl
size-mirror (node l x r) = omega (size-mirror l, size-mirror r)
```

ゴールは `suc (size (mirror r) + size (mirror l)) ≡ suc (size l + size r)` です。2 つの仮定を `omega` に渡せば、足し算の交換律も含めて片づきます。タクティクは帰納法をしてくれないので、**再帰呼び出しを自分で事実として渡す** のが決まった型です。

## やってみよう

1. `sum-append` の 2 番目の節で、`sum-append xs ys` の代わりに `sum-append (x ∷ xs) ys` と書くとどうなるでしょう（`NotStructural` になるはずです）。
2. `rw (mirror-mirror l, mirror-mirror r) refl` を `rw (mirror-mirror l) ?rest` にして、残ったゴールを読みましょう。
