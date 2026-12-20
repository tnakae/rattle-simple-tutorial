# 写経で学ぶ Rattle と AnTT

> English version → [README.md](README.md)

Rattle は Rust に似た言語で、契約（`requires` / `ensures`）と証明を AnTT という証明支援系で書きます。このチュートリアルでは、短いコードを手で打ち込み（写経し）、検査器の出力を読みながら進めます。最後には、`rattle/examples/ray_tracer` と同じ「アルゴリズム・仕様・実装を証明でつなぐ」構成を、小さな例で一から組み立てます。

Rust や証明支援系の経験は前提にしていません。第 2〜4 章で必要な Rust を学び、第 7 章で AnTT の読み方を学びます（Lean 4 を知っている人向けの比較もあります）。

元になった資料は次のとおりです。細部で迷ったらこちらを参照してください。

| 資料 | 場所 |
|---|---|
| Rattle のガイドとリファレンス | [`rattle/docs/GUIDE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md), [`rattle/docs/REFERENCE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md) |
| AnTT の入門書 | [`antt/docs/primer.md`](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md) と `primer-*.md` |
| 証明付きの小さなプログラム | [`rattle/tests/programs`](https://github.com/anthropics/rattle/blob/main/rattle/tests/programs/README.md) |
| 証明なしの最初のプログラム | [`rattle/tests/first_programs`](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs) |
| 書き方の要点 | [`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md), [`skills/antt/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/antt/SKILL.md) |

## ディレクトリの配置

このリポジトリは、[Rattle のリポジトリ](https://github.com/anthropics/rattle) を **同じ階層に `rattle` という名前で** 置いて使う前提です。付属のコードの設定ファイルは、相対パス `../rattle` でそれを参照します。

```
work/
├── rattle/                     # git clone https://github.com/anthropics/rattle
│   ├── antt/                   #   AnTT と標準ライブラリ (antt/lib)
│   └── rattle/                 #   Rattle のコンパイラとライブラリ
└── rattle-simple-tutorial/     # このリポジトリ
    ├── README.md               #   英語版の目次
    ├── README_ja.md            #   日本語版の目次 (このファイル)
    ├── docs/                   #   英語版の各章 (01-setup.md 〜 17-roots.md と付録)
    ├── docs_ja/                #   日本語版の各章
    ├── rust/                   #   第 2〜4 章の Rust の例 (cargo で動く)
    ├── antt/                   #   第 7〜12 章の AnTT プロジェクト
    ├── lean/                   #   第 7 章の Lean 4 との比較 (任意)
    └── crates/                 #   第 17 章の Bazel モジュール (roots / isqrt / app)
```

別の場所に置く場合は、次のファイルのパスを書き換えてください。

| ファイル | 参照先 |
|---|---|
| `antt/antt-project.json` | `../../rattle/antt/lib`, `../../rattle/antt/lib/native` |
| `crates/roots/antt-project.json` | `../../../rattle/antt/lib`, `../../../rattle/antt/lib/native` |
| `crates/MODULE.bazel` | `../../rattle/rattle` |
| `crates/.bazelrc` | `../../rattle/rattle/user.bazelrc` |

本文から Rattle のリポジトリ内のファイルへのリンクは、GitHub 上の `main` ブランチを指しています。

## 目次

### 第 I 部 Rust の文法から Rattle へ

Rattle のコードの部分は Rust の文法をそのまま使うので、まず Rust を必要な分だけ学びます。各節に「Rattle では」という囲みを置き、Rust との違いを示します。Rust を知っている人は第 5 章から読んでかまいません。

1. [環境を用意する](docs_ja/01-setup.md): Rust・AnTT・Rattle の準備
2. [Rust 入門 1：値・変数・型・関数・制御構文](docs_ja/02-rust-basics.md)
3. [Rust 入門 2：所有権・借用・構造体・列挙型](docs_ja/03-rust-ownership.md)
4. [Rust 入門 3：Vec・スライス・トレイト・ジェネリクス・クロージャ](docs_ja/04-rust-collections.md)
5. [Rust 方言で最初のプログラム](docs_ja/05-rust-dialect.md): `hello` と `rpn` を Rattle で動かす
6. [Rust と Rattle の違い](docs_ja/06-plain-rattle.md): 増える構文、証明の義務、線形型、`#[total]` の一覧

### 第 II 部 AnTT の初歩と定理証明

7. [AnTT の読み方](docs_ja/07-antt-reading.md): 記号・関数の型・命題の読み方、Lean 4 との比較
8. [AnTT の検査ループ](docs_ja/08-antt-loop.md): プロジェクト、`antt check`、穴 `?`
9. [データ型と関数](docs_ja/09-antt-data.md): `ℕ`、`List`、`data`、`record`、`unfolding`、`unfoldable`、`abbrev`
10. [等式と帰納法](docs_ja/10-antt-proofs.md): `refl`、`sym`、`∙`、`ap`、`rw`。穴を一手ずつ埋める実演付き
11. [タクティク](docs_ja/11-antt-tactics.md): `omega`、`grind`、`grind_qf`、`absurd`
12. [仕様を書く](docs_ja/12-antt-specs.md): 述語、関係、存在、一意性

### 第 III 部 `src/`・`specs/`・`proofs/` でクレートを作る

13. [最初の契約と証明](docs_ja/13-first-contract.md): `max` と `larger`、`needs` と `known`
14. [ループと不変条件](docs_ja/14-loops.md): `proofs/Invariants.antt`、測度、既定のタクティク
15. [型の不変条件・モデル・クレート間の証明](docs_ja/15-models-and-crates.md): `Model`、ゴーストフィールド、`main` の主張

### 第 IV 部 アルゴリズム・仕様・実装を証明でつなぐ

16. [ray_tracer の三層構造を読む](docs_ja/16-ray-tracer.md): 方程式、仕様、実装と、二つの定理
17. [小さな三層構造を作る：整数平方根](docs_ja/17-roots.md): `roots`（仕様とアルゴリズム）、`isqrt`（実装）、`app`（主張）

### 付録

- [用語集](docs_ja/appendix-glossary.md)
- 記号の一覧と入力のしかた：[第 7 章 7.1](docs_ja/07-antt-reading.md#71-記号の一覧と入力)

## 付属のコード

| フォルダ | 中身 | 検査の状況 |
|---|---|---|
| [`rust/`](rust) | 第 2〜4 章の Rust の例。`cargo run --example 名前` で動く | Rust 1.100 で全部実行し、出力を本文に載せている |
| [`antt/`](antt) | 第 7〜12 章の AnTT コード。`antt check src` で検査する独立プロジェクト | `antt check src` で全部受理されることを確認済み |
| [`lean/`](lean) | 第 7 章の Lean 4 との比較 | `lean Compare.lean`（Lean 4.37.1）で検査済み |
| [`crates/roots/specs`](crates/roots/specs/Lib.antt) | 第 17 章の仕様・アルゴリズム・定理 | `antt check specs` で確認済み |
| [`crates/`](crates) の `.rt` と `proofs/` | 第 17 章の Rattle 実装とその証明 | x86-64 Linux の Rattle コンパイラで、第 17 章 17.6 の手順どおりに検査済み（`bazel build` が exit 0、`app` の終了ステータスが 42） |

第 5 章以降の Rattle コードは、原則として Rattle のリポジトリの CI で証明が通っているファイル（`rattle/tests/...`）から引用し、引用元を書いています。第 5・13・14・15 章の写経用のコードは、本文のとおりに組み立てた外部モジュール（第 1 章 1.4）でも、x86-64 Linux でビルドと証明が通ることを確認しています。

コードのコメントは、日本語版でも英語で書いています。打ち込んだものが付属のファイルと一致するようにするためです。

## 進め方

- コードは貼り付けずに打ち込んでください。`→`、`≡`、`λ`、`ℕ` などの記号の入力も練習のうちです（入力のしかたは第 7 章 7.1）。
- 各章の「やってみよう」は、わざと壊して検査器の反応を見る課題です。正しいコードが通ることと同じくらい、誤ったコードが拒否されることを確かめるのが大切です。
- 第 2〜4 章（Rust）と第 7〜12 章（AnTT）は Mac でも Linux でも動きます。Rattle が対応しているのは x86-64 Linux だけなので、第 5・6 章と第 III・IV 部の Rattle のビルドは Linux 機で進めてください。

## 出典とライセンス

このチュートリアルは、[Rattle のリポジトリ](https://github.com/anthropics/rattle)（`rattle/tests/programs`、`rattle/tests/first_programs`、`rattle/docs`、`skills/`、`rattle/examples/ray_tracer`）のコードを引用しています。Rattle のリポジトリは [Apache License 2.0](https://github.com/anthropics/rattle/blob/main/LICENSE) で公開されています。引用した箇所には、それぞれ元のファイルを示しています。
