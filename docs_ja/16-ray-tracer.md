# 第 16 章 ray_tracer の三層構造を読む

> English version → [Chapter 16 Reading the three layers of ray_tracer](../docs/16-ray-tracer.md)

[`rattle/examples/ray_tracer`](https://github.com/anthropics/rattle/blob/main/rattle/examples/ray_tracer/README.md) は、浮動小数点で動く高速なレイトレーサを、実数上の物理モデルに対して証明した例です。ここでは全部を読むのではなく、**どういう構成で「アルゴリズム・仕様・実装」をつないでいるか** を読み取ります。第 17 章では、同じ構成を小さな例で作ります。

## 16.1 三つの層と二つの定理

```
 ┌───────────────────────────┐
 │ 1. 方程式 solution          │  レンダリング方程式。画素の「真の値」(実数の積分)
 └───────────▲───────────────┘
             │ 定理 SpecConverges: 仕様の期待値は真の値に収束する
 ┌───────────┴───────────────┐
 │ 2. 仕様 picture             │  実数上の非決定的なパストレーサ。許される画像の「集合」
 └───────────▲───────────────┘
             │ 定理: render の結果 ∈ picture (各実装の ensures)
 ┌───────────┴───────────────┐
 │ 3. 実装 render (plain/fast) │  f64 / f32・SIMD・BVH・スレッドの Rattle プログラム
 └───────────────────────────┘
```

| 層 | 中身 | 置き場所 |
|---|---|---|
| 方程式 | `gather`, `Solves`, `solution` | `equation/specs/Equation.antt` |
| 仕様 | `radiance`, `pixel`, `picture` | `optics/specs/Light.antt`, `Picture.antt`, `Solids.antt`, `May.antt` |
| 実装 | `render` | `plain/src/lib.rt`, `fast/src/lib.rt` |
| 方程式と仕様の定理 | `SpecConverges`, `PictureShowsEstimate` | `equation/specs/Limit.antt`, `Bias.antt` |
| 仕様そのものについての定理 | `HitIsUnique`, `ShutRoomIsDark` など | `theorems/specs/Lib.antt` |

## 16.2 クレートの分け方

```
optics/    仕様: 型 (Scene など) と、許される画像の定義        ← 契約が参照する言葉
equation/  方程式と、仕様がそれに収束するという定理
theorems/  仕様が意図どおりであることの検査 (定理)
lemmas/    実装の証明に使う補題 (浮動小数点の誤差など)
plain/     素直な実装と、その証明
fast/      高速な実装と、その証明
claim/     プログラム全体 (main) の主張
```

**仕様のクレートは実装に依存しない** ことに注意してください。`plain` と `fast` はどちらも `optics` の `picture` を `ensures` で参照し、互いには依存しません。

`theorems` と `equation` のように、**定理だけを載せたクレート** もあります。`theorems/src/lib.rt` は次のとおりです。

```rattle
#![total]

/// It does nothing, and builds only if each theorem is proved.
pub fn hold<level l>()
where
    l >= 1,
    logic l
    ensures {
        specs.AimIsExact × specs.HitIsFirst × specs.HitIsUnique × specs.BallIsQuadratic
        × ...
    }
{}
```

何もしない関数の `ensures` に定理を並べ、`proofs/Lib.antt` で 1 つのゴール `hold-returns` に、各定理の証明の組で答えます。こうすれば「このクレートがビルドできた = 定理がすべて証明された」となります。（`<level l> where l >= 1, logic l` は、実数を扱う命題が `Type 1` に住むためのものです。）

## 16.3 仕様は「許される結果の集合」

仕様の中心は非決定性を表す `May` です（`optics/specs/May.antt`）。

```antt
abbrev pub May {ℓ} : Type ℓ → Type (ℓ ⊔ 2)
May A = A → Type 1          -- A の部分集合 (述語)

abbrev pub ◌∈◌ ... 
a ∈ set = set a

abbrev pub only ...
only a b = a ≡ b             -- その値だけを許す

◌or◌ one other a = (a ∈ one) ⊎ (a ∈ other)   -- どちらでもよい
```

`May A` は「`A` の値のうち、どれなら許されるか」を表す述語、つまり **第 12 章の「関係としての仕様」** です。`do` 記法では、`x ← set` が「集合から何か 1 つ選ぶ」、矢印のない行が「選んだものが満たすべき条件」です。

仕様は交点計算のアルゴリズムを持ちません。「ある `t` で当たり、それより手前では何にも遮られない」という条件だけを書き、さらに許容誤差 ε を設けて、浮動小数点の丸めで当たり・外れが入れ替わることを許しています。

```antt
unfoldable pub Passes : Ray → Shape → (t : ℝ) → Type 1
Passes ray shape t = (s : ℝ) → (𝟘 < s) × (s < t) → ¬ (along ray s ∈ grown shape 𝟘)

unfoldable pub Touches : Ray → Shape → (t : ℝ) → Type 0
Touches ray shape t = (𝟘 < t) × (along ray t ∈ grown shape ε)
```

## 16.4 実装は仕様の集合に入ることを証明する

`plain/src/lib.rt` の `render`:

```rattle
pub fn render<level l>(scene: &Scene) -> Vec<Color>
where
    l >= 1,
    logic l
    ensures { result ∈ picture (1 ÷ 1_000_000_000) lines scene.now }
{
    let mut pixels = Vec::new();
    for at in 0..scene.width as u32 * scene.height as u32 {
        pixels.push(Tracer { scene }.pixel(at));
    }
    pixels
}
```

`result ∈ picture ...` が「この実装の結果は、仕様が許す画像の 1 つである」という主張です。`plain` は仕様の関数を **1 つずつ写した** 実装で、各関数の契約が仕様の対応する関数を参照しています。

```rattle
pub(crate) fn pixel(self, at: u32) -> Color
    requires { at < self.scene.now.width * self.scene.now.height }
    ensures { result ∈ spec.pixel ε self.scene.now lines.throws at }
```

ループの不変条件（`plain/proofs/Invariants.antt`）は、「ここまでに作った画素の列は、仕様の `each` が許すものだ」という形です。

```antt
abbrev pub render {𝓁} : given.render-given {𝓁, _}
render = record {
  loop-at = λ now.
      (now.at ≤ now.at-end) × (now.pixels ∈ each now.at (pixel ε now.scene.now lines.throws));
}
```

第 14 章の「処理済みの部分についての主張」と同じ形をしています。

`fast` は、SIMD・BVH・スレッド・インラインアセンブリを使いますが、**同じ `picture` に対して** 証明されています。仕様が計算方法を決めていないので、最適化はすべて「仕様が実装に委ねた自由」の範囲で行われます。

## 16.5 仕様そのものを疑う

非決定的な仕様は実装の自由を広げますが、意図しない結果まで許してしまう危険もあります。そこで `theorems` クレートで、仕様についての定理を証明しています。

- ε = 0 のとき、球との交点は教科書の 2 次方程式の解に一致する（`BallIsQuadratic`）
- 当たる点は一意（`HitIsUnique`）
- ε より厚い壁で閉じた部屋には光が漏れない（`ShutRoomIsDark`）

さらに `equation` クレートで、仕様が物理の方程式に収束すること（`SpecConverges`）を証明しています。その過程で、シーンが「退化していない」ための条件（`IsOrdinary`）が必要になり、デモのシーンにあった z-fighting という実際のバグが見つかりました。

## 16.6 読む順番

1. `README.md`（全体像）
2. `optics/specs/May.antt` → `Solids.antt` → `Light.antt` → `Picture.antt`（仕様）
3. `plain/src/lib.rt` → `picture.rt` → `light.rt`（素直な実装と契約）
4. `plain/proofs/Invariants.antt`、`plain/specs/Refines.antt`（実装と仕様の対応）
5. `theorems/src/lib.rt` と `theorems/specs/Lib.antt`（仕様の検査）
6. `equation/specs/Equation.antt` → `Limit.antt`（方程式と収束）

## 16.7 第 17 章への対応表

| ray_tracer | 第 17 章（整数平方根） |
|---|---|
| `solution`（方程式・真の値） | `RootIsUnique`：仕様を満たす値はただ 1 つ |
| `picture`（非決定的な仕様） | `IsRoot n r`：許される答えの関係 |
| 仕様についての定理（`theorems`） | `AlgorithmsAreRoots`, `SpecPinsLinear` |
| `plain` / `fast`（実装） | `isqrt`：奇数の和で平方数をたどる Rattle 実装 |
| `claim`（`main` の主張） | `app`：終了ステータスが 42 |
