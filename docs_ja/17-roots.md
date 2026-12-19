# 第 17 章 小さな三層構造を作る：整数平方根

> English version → [Chapter 17 Building three small layers: the integer square root](../docs/17-roots.md)

第 16 章で見た ray_tracer の構成を、整数平方根（`n` に対して `r * r ≤ n < (r + 1) * (r + 1)` となる `r`）で再現します。完成品は [`crates/`](../crates) にあります。

```
crates/                           Bazel モジュール (第 1 章 1.4 の形)
├── MODULE.bazel, .bazelrc, .bazelversion
├── roots/    仕様・アルゴリズム・定理      (ray_tracer の optics + equation + theorems)
│   ├── specs/Lib.antt
│   ├── src/lib.rt                  定理を ensures に並べた hold()
│   └── proofs/Lib.antt
├── isqrt/    Rattle の実装               (ray_tracer の plain)
│   ├── src/lib.rt
│   └── proofs/Invariants.antt, Lib.antt
└── app/      プログラム全体の主張          (ray_tracer の claim)
    ├── src/main.rt
    └── proofs/Lib.antt
```

証明のつながりは次のとおりです。

```
  アルゴリズム linear / bisect (AnTT の関数)
        │  linear-correct, bisect-correct
        ▼
  仕様 IsRoot n r ──── root-unique: 仕様を満たす r はただ 1 つ
        ▲
        │  isqrt の ensures (ループ不変条件で証明)
  実装 isqrt (Rattle)
        │
        ▼  root-unique から
  主張 main は 42 を返す
```

> **検証の状況**：`roots/specs/Lib.antt` は AnTT の検査器で受理されることを確認済みです（`antt check specs`）。`.rt` ファイルと `proofs/` も、x86-64 Linux 上の Rattle コンパイラ（Rattle のリポジトリの 2026-12-17 の版、Bazel 9.3.1）で 17.6 の手順どおりに検査し、`bazel build //roots //isqrt //app` が exit 0、`bazel run //app` の終了ステータスが 42 になることを確認済みです。

## 17.1 仕様の層：`IsRoot` と一意性

まず、**何を計算すべきか** を関係として書きます（第 12 章 12.2）。

```antt
from Prim.Native.Nat use suc, zero, ℕ, ◌*◌, ◌+◌, ◌-◌, ◌/◌, ◌<◌, ◌≤◌
from native.Bool use leb, ltb
from std.Bool use cond
from std.Logic use inl, inr, ◌⊎◌
from std.Path use refl, subst, ◌≡◌

-- ---- Specification: r is the integer square root of n
abbrev pub IsRoot : ℕ → ℕ → Type 0
IsRoot n r = (r * r ≤ n) × (n < (r + 1) * (r + 1))
```

次に、この仕様が **答えを一つに決める** ことを証明します。これが ray_tracer の「仕様から真の値へ」に当たる定理です。

```antt
-- Lemma: squaring is monotone (omega does no nonlinear reasoning, so the difference d is made a variable and expanded)
sq-mono-by : (a b d : ℕ) → b ≡ a + d → a * a ≤ b * b
sq-mono-by a b d e = rw e omega

pub sq-mono : (a b : ℕ) → a ≤ b → a * a ≤ b * b
sq-mono a b h = sq-mono-by a b (b - a) omega

pub root-unique : (n a b : ℕ) → IsRoot n a → IsRoot n b → a ≡ b
root-unique n a b p q =
    let ab = sq-mono (a + 1) b in
    let ba = sq-mono (b + 1) a in
    let cases : (a + 1 ≤ b) ⊎ (b + 1 ≤ a) ⊎ (a ≡ b) = omega in
    elim cases [
      | inl lt ↦ absurd (omega (ab lt))
      | inr rest ↦ elim rest [ inl gt ↦ absurd (omega (ba gt)) | inr same ↦ same ]
    ]
```

証明の考え方：

- `sq-mono-by`：`b ≡ a + d` で `b` を書き換えると、ゴールは `a * a ≤ (a + d) * (a + d)` になります。`omega` は積を展開し（第 11 章 11.4）、`a * a + 2 * a * d + d * d` の非線形の項を非負の未知数として扱うので、これで閉じます。
- `root-unique`：`a < b` なら `(a + 1)² ≤ b² ≤ n < (a + 1)²` で矛盾、`b < a` も同様、残るのは `a ≡ b` です。3 通りの場合分けそのものを `omega` に作らせ（第 11 章 11.6）、矛盾する場合は `absurd` で閉じます。

## 17.2 アルゴリズムの層：2 つの参照アルゴリズム

AnTT の関数として、実行できるアルゴリズムを 2 つ書きます。再帰は構造的でなければならないので、**燃料**（`fuel`。回数の上限）を引数に取ります。

```antt
-- Algorithm 1: count r up one at a time (fuel makes it structural recursion)
abbrev pub climb : (fuel n r : ℕ) → ℕ
climb zero n r = r
climb (suc fuel) n r = cond (leb ((r + 1) * (r + 1)) n) (climb fuel n (r + 1)) r

abbrev pub linear : ℕ → ℕ
linear n = climb (suc n) n 0
```

正しさの証明は、**ループ不変条件を仮定に持つ一般化された補題** を帰納法で示す、という形をとります。`r * r ≤ n` が不変条件で、`n < r + fuel` が「燃料が足りる」ことです。

```antt
pub climb-correct : (fuel n r : ℕ) → r * r ≤ n → n < r + fuel → IsRoot n (climb fuel n r)
climb-correct zero n r low within = (low, omega)
climb-correct (suc fuel) n r low within =
    let cases : ((r + 1) * (r + 1) ≤ n) ⊎ (n < (r + 1) * (r + 1)) = omega in
    elim cases [
      | inl up ↦ let ih = climb-correct fuel n (r + 1) up omega in grind
      | inr stop ↦ grind
    ]

pub linear-correct : (n : ℕ) → IsRoot n (linear n)
linear-correct n = climb-correct (suc n) n 0 omega omega
```

- 燃料が尽きた場合：`n < r`。`(r + 1)²` を展開すれば `r * r + 2r + 1 > n` なので `omega` で閉じます。
- 次の平方が `n` 以下の場合：`r + 1` で再帰します（`ih` が帰納法の仮定）。`grind` は `leb (...) n ≡ true` を使って `cond` を開き、`ih` と合わせます。
- そうでない場合：`r` 自身が答えです。

2 つ目は二分探索です。`lo * lo ≤ n < hi * hi` を保ちながら区間を半分にします。

```antt
abbrev pub search : (fuel n lo hi : ℕ) → ℕ
search zero n lo hi = lo
search (suc fuel) n lo hi =
    let mid = (lo + hi) / 2 in
    cond (ltb (lo + 1) hi) (cond (leb (mid * mid) n) (search fuel n mid hi) (search fuel n lo mid)) lo

abbrev pub bisect : ℕ → ℕ
bisect n = search (suc n) n 0 (suc n)

pub search-correct : (fuel n lo hi : ℕ)
    → lo * lo ≤ n → n < hi * hi → lo < hi → hi ≤ lo + fuel + 1
    → IsRoot n (search fuel n lo hi)
search-correct zero n lo hi low high order width = let one : hi ≡ lo + 1 = omega in (low, subst (λ h. n < h * h) one high)
search-correct (suc fuel) n lo hi low high order width =
    let mid = (lo + hi) / 2 in
    let wide : (lo + 1 < hi) ⊎ (hi ≡ lo + 1) = omega in
    elim wide [
      | inr one ↦ grind
      | inl more ↦
          let cases : (mid * mid ≤ n) ⊎ (n < mid * mid) = omega in
          elim cases [
            | inl up ↦ let ih = search-correct fuel n mid hi up high omega omega in grind
            | inr down ↦ let ih = search-correct fuel n lo mid low down omega omega in grind
          ]
    ]

pub bisect-correct : (n : ℕ) → IsRoot n (bisect n)
bisect-correct n = search-correct (suc n) n 0 (suc n) omega omega omega omega
```

燃料が尽きた場合は `hi ≡ lo + 1` なので、`subst` で `n < hi * hi` を `n < (lo + 1) * (lo + 1)` に移します（ここで `rw` を使うと、書き換える場所が見つからないと言われます。エラーの文面を読んでみてください）。`omega` は `(lo + hi) / 2` のような定数での割り算も扱えるので、`lo < mid < hi` は `omega` が示します。

## 17.3 定理を組み合わせる

一意性と 2 つの正しさから、**2 つのアルゴリズムが同じ値を返す** ことが、計算を比べずに出てきます。

```antt
pub algorithms-agree : (n : ℕ) → linear n ≡ bisect n
algorithms-agree n = root-unique n (linear n) (bisect n) (linear-correct n) (bisect-correct n)

pub root-1764 : (r : ℕ) → IsRoot 1764 r → r ≡ 42
root-1764 r p = root-unique 1764 r 42 p (omega, omega)

linear-1764 : linear 1764 ≡ 42
linear-1764 = refl

bisect-1764 : bisect 1764 ≡ 42
bisect-1764 = refl
```

`linear-1764` と `bisect-1764` は計算で確かめた値です（`antt nf` でも計算できます）。`root-1764` は、仕様を満たすものは 42 しかないという、計算に頼らない主張です。

最後に、Rattle の契約から参照できるよう、定理に型として名前を付けます。

```antt
abbrev pub RootIsUnique : Type 0
RootIsUnique = (n a b : ℕ) → IsRoot n a → IsRoot n b → a ≡ b

abbrev pub AlgorithmsAreRoots : Type 0
AlgorithmsAreRoots = ((n : ℕ) → IsRoot n (linear n)) × ((n : ℕ) → IsRoot n (bisect n))

abbrev pub SpecPinsLinear : Type 0
SpecPinsLinear = (n r : ℕ) → IsRoot n r → r ≡ linear n

pub spec-pins-linear : SpecPinsLinear
spec-pins-linear n r p = root-unique n r (linear n) p (linear-correct n)
```

`SpecPinsLinear` は「**仕様を満たす実装は、どれも参照アルゴリズム `linear` と同じ値を返す**」という定理です。17.4 の実装は仕様に対して証明するだけで、この定理によって自動的にアルゴリズムとも一致します。

### AnTT だけで検査する

このファイルは `std` と `native` しか取り込まないので、Rattle がなくても検査できます。`roots/antt-project.json` は `src` を `specs` に向けています。

```sh
cd crates/roots
antt check specs       # 20 declaration(s) admitted, 0 not
```

### roots クレートの残り

`roots/src/lib.rt`：ray_tracer の `theorems` と同じく、何もしない関数の `ensures` に定理を並べます。

```rattle
#![total]

pub fn hold()
    ensures { specs.RootIsUnique × specs.AlgorithmsAreRoots × specs.SpecPinsLinear }
{}
```

`roots/proofs/Lib.antt`：ゴール `hold-returns` に、定理の証明の組で答えます。

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.roots.crate.needs
from Rattle.roots.specs use bisect-correct, linear-correct, root-unique, spec-pins-linear

pub hold-returns {𝓁} : needs.hold-returns-goal {𝓁}
hold-returns _ = (root-unique, (linear-correct, bisect-correct), spec-pins-linear)
```

`roots/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "roots",
    deps = ["@rattle//library/std"],
)
```

## 17.4 実装の層：`isqrt`

実装では、AnTT のアルゴリズムをそのまま写すのでなく、**掛け算を使わない** 方法を選びます。`1 + 3 + 5 + ... + (2r - 1) = r²` なので、奇数を足していけば平方数を順にたどれます。これなら演算の証明義務が線形算術だけで片づきます。

`isqrt/src/lib.rt`:

```rattle
#![total]

ghost { from Rattle.roots.specs use IsRoot };

pub fn isqrt(n: u32) -> u32
    ensures { IsRoot n result }
{
    let wide = n as u64;
    let mut square: u64 = 0; // always r * r
    let mut odd: u64 = 1; // always 2 * r + 1
    let mut r: u64 = 0;
    while square + odd <= wide {
        square += odd;
        odd += 2;
        r += 1;
    }
    r as u32
}
```

- `ghost { from Rattle.roots.specs use IsRoot };` で、別のクレートの仕様を契約に取り込みます（ray_tracer の `plain` が `optics` の `picture` を取り込むのと同じ）。
- 契約は **仕様 `IsRoot` だけ** です。アルゴリズムとの一致は `SpecPinsLinear` から出るので、ここには書きません。

`isqrt/proofs/Invariants.antt`：ループは条件で最初に読む変数 `square` から `loop-square` と呼ばれます。

```antt
from RattleGenerated.Prelude use ThisTarget
mod invariants ⦃this_target : ThisTarget⦄ where

from Prim.Native.Nat use ◌*◌, ◌+◌, ◌-◌, ◌≤◌
from Rattle.isqrt.crate.given use isqrt-given
from std.Path use ◌≡◌

abbrev pub isqrt {𝓁} : isqrt-given {𝓁, _}
isqrt = record {
  loop-square = λ now.
      (now.square ≡ now.r * now.r)
      × (now.odd ≡ 2 * now.r + 1)
      × (now.square ≤ now.wide)
      × (now.r ≤ now.square)
      × (now.wide ≡ now.n);
  loop-square-measure = λ now. now.wide - now.square;
}
```

各項が何に効くかを確かめておきます。**不変条件はすべて線形の事実（`r * r` を 1 つの未知数とみなす）から保存される** ように選んであります。

| 項 | 役割 |
|---|---|
| `square ≡ r * r` | 抜けたときに `IsRoot` の前半。保存は `r*r + 2r + 1 ≡ (r+1)*(r+1)`（`omega` が展開する） |
| `odd ≡ 2 * r + 1` | 抜けたときに `n < (r+1)*(r+1)` を出す |
| `square ≤ wide` | ループの条件から保存される |
| `r ≤ square` | `r + 1 ≤ square + odd` は線形に保存される。`odd ≤ 2n + 1` と `r as u32` が収まることを示すのに使う |
| `wide ≡ n` | `wide` と引数 `n` をつなぐ |
| 測度 `wide - square` | `odd ≥ 1` なので毎回減る |

オーバーフローについては、`square ≤ wide < 2³²`、`odd = 2r + 1 ≤ 2·square + 1 < 2³³` から、`square + odd` も `odd + 2` も `r + 1` も `u64` に収まります。

`isqrt/proofs/Lib.antt`：残りのゴールは既定のタクティクに任せます。

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

`isqrt/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "isqrt",
    deps = [
        "//roots",
        "@rattle//library/std",
    ],
)
```

## 17.5 主張の層：`app`

最後に、プログラム全体の主張を書きます。`main` は「終了ステータスは 42」と約束します。

`app/src/main.rt`:

```rattle
#[total]
fn main() -> u8
    ensures { result ≡ 42 }
{
    let r = isqrt::isqrt(1764);
    prove! { r ≡ 42 };
    r as u8
}
```

`prove!` は、本体の途中で事実を 1 つ主張し、ゴール `prove` を作ります。以降のゴール（`r as u8` が収まること、`ensures`）は `known.prove` として使えます。

`app/proofs/Lib.antt`:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.app.crate.needs use main-prove-goal
from Rattle.roots.specs use root-1764

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic

pub main-prove {𝓁} : main-prove-goal {𝓁}
main-prove known = root-1764 _ known.isqrt-r.ensures.value
```

`known.isqrt-r` は「`isqrt` を呼んで結果を `r` に受けた」段階で、`.ensures.value` がその（名前のない最初の）`ensures` 節、つまり `IsRoot 1764 r` です。それを `root-1764` に渡せば `r ≡ 42` が出ます。**`isqrt` の本体には一切触れず、契約（仕様）と仕様についての定理だけで主張を証明している** ことに注目してください。`isqrt` を二分探索に差し替えても、契約が同じならこの証明はそのまま通ります。

`app/BUILD.bazel`:

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "//isqrt",
        "//roots",
        "@rattle//library/std",
    ],
)
```

## 17.6 ビルドして確かめる（x86-64 Linux）

`MODULE.bazel` の `path` は、隣に置いた Rattle のリポジトリの `rattle/` フォルダを指しています（`../../rattle/rattle`）。置き場所が違う場合は、`crates/MODULE.bazel` と `crates/.bazelrc` のパスを書き換えてください。

```sh
cd crates
bazel run //roots:roots.dev
bazel run //isqrt:isqrt.dev
bazel run //app:app.dev
bazel build //roots //isqrt //app   # 全部 exit 0 なら検証済み
bazel run //app; echo $?            # 42
```

ゴールが残ったときの手順（第 13・14 章のおさらい）：

1. `.dev` の出力で、残ったゴールの名前と、使える事実（`known.…`）を読む。名前は推測せずコピーする
2. そのゴールが、表示された事実から本当に成り立つかを考える。成り立たないなら不変条件が弱い。`omega` / `grind` の反例を読む
3. 成り立つなら、その 1 つに `pub isqrt-ゴール名 {𝓁} : isqrt-ゴール名-goal {𝓁}` で答えるか、補題を `default_tactic` に足す。たとえば `(r + 1) * (r + 1)` の展開で詰まるなら、第 11 章の `square-step` を補題にして足す
4. 最後に本体をわざと壊して（`odd += 2` を `odd += 1` にするなど）、ビルドが落ちることを確かめる

## 17.7 発展課題

1. **二分探索の実装**：`isqrt` を二分探索で書き直し、同じ `ensures { IsRoot n result }` で証明しましょう。不変条件は `search-correct` の仮定（`lo * lo ≤ n`、`n < hi * hi`、`lo < hi`）がそのまま使えます。`mid * mid` のオーバーフローの証明には非線形の推論が要るので、`sq-mono`（`mid ≤ 65536` から `mid * mid ≤ 65536 * 65536`）を `default_tactic` に足すか、そのゴールに手で答えます。`app` の証明は変更なしで通るはずです。
2. **アルゴリズムとの一致を契約にする**：`isqrt` に `ensures agrees { result ≡ linear n }` を足して証明してみましょう。`returns-clause-agrees` のゴールに、ループを抜けたときの事実から `IsRoot` を組み立て、`spec-pins-linear` を当てます。
3. **仕様を疑う**：`IsRoot` の後半 `n < (r + 1) * (r + 1)` を消すとどうなるでしょう。`isqrt` は常に 0 を返しても証明が通ってしまい、`root-unique` は証明できなくなります。仕様についての定理（`roots` の `hold`）が、弱すぎる仕様を見つける役割を果たすことを確かめてください。

## まとめ

| 層 | このチュートリアル | 結ぶ定理 |
|---|---|---|
| 仕様 | `IsRoot`（関係） | `root-unique`：答えはただ 1 つ |
| アルゴリズム | `linear`, `bisect`（AnTT の関数） | `linear-correct`, `bisect-correct`, `algorithms-agree` |
| 実装 | `isqrt`（Rattle） | `ensures { IsRoot n result }`（不変条件で証明） |
| 主張 | `main` は 42 を返す | `root-1764`（仕様だけから） |

この構成なら、実装を速くしても仕様の層と主張の層は変わりません。ray_tracer の `plain` と `fast` が同じ `picture` に対して証明されているのと同じことを、小さな規模で再現しました。
