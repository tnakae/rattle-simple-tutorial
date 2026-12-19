# 第 1 章 環境を用意する

> English version → [Chapter 1 Setting up](../docs/01-setup.md)

このチュートリアルで使う道具は次のとおりです。

| 道具 | 役割 | 使う章 | 動く環境 |
|---|---|---|---|
| Rust（`cargo`） | 普通の Rust のコンパイラ。Rust の文法の練習に使う | 第 2〜4 章 | どこでも（Mac も可） |
| `antt` | AnTT の検査器。定義と証明を検査する | 第 7〜12 章、第 17 章の `specs/` | どこでも（Mac も可） |
| `rattle` と Bazel のルール | Rattle のコンパイラ。コードから証明のゴールを作り、AnTT で検査し、実行ファイルを出す | 第 5・6 章、第 13〜17 章 | x86-64 Linux（AVX2）、メモリ 16 GiB 以上 |
| Lean 4（任意） | 第 7 章の比較用 | 第 7 章 7.11 | どこでも |

Rattle が対応しているのは **x86-64 Linux だけ** です（[`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#limitations)）。コンパイラのビルドも、証明の検査も、できた実行ファイルの実行も Linux で行います。Mac（Apple silicon を含む）では、Rust・AnTT・Lean の章（第 2〜4 章、第 7〜12 章、第 17 章の `specs/`）を進め、Rattle の部分は Linux 機（またはそのリモート環境）で行ってください。

## 1.0 Rust を入れる（全員）

[rustup](https://rustup.rs) の手順で入れます。AnTT のビルドにも Rust が要るので、全員が必要です。

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo --version
cd rust                      # このチュートリアルの rust/
cargo run --example e02_values
```

`3 apples cost 360 yen` と表示されれば準備完了です。

## 1.1 AnTT を作る（全員）

Rattle のリポジトリ（このチュートリアルと同じ階層の `../rattle`。README の「ディレクトリの配置」を参照）の `antt/` で次を実行します。

```sh
cd ../rattle/antt        # Rattle のリポジトリの antt/
cargo build --release -p antt
./target/release/antt --help
```

リリースビルドは全体をまとめて最適化する設定（`lto = "fat"`、`codegen-units = 1`）なので、10 分前後かかります（32 コアの x86-64 Linux で約 9 分半）。最後の `antt` 本体のコンパイルは 1 コアしか使わないため、止まったように見えますが、そのまま待ってください。

`../rattle/antt/target/release/antt` ができれば完了です。以下では、これにパスが通っているものとして `antt` と書きます。

> Mac では「`/proc/self/exe` が開けないのでキャッシュを使わない」という注意が毎回出ますが、検査の結果には影響しません。

## 1.2 Rattle のコンパイラを作る（Linux）

[`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) のとおり、コンパイラは自分自身で書かれていて、AnTT からブートストラップします。12 コアで 4〜6 時間かかり、32 GiB のメモリが要ります。

```sh
cd ../rattle/rattle      # Rattle のリポジトリの rattle/
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh            # できあがりは build/rattle
```

始める前に `rattle/build/rattle` がすでにあるか確かめてください。あれば、この手順は要りません。Bazel は [Bazelisk](https://bazel.build/install/bazelisk) を `bazel` という名前で入れておきます。

動作確認として、入力をそのまま出力するプログラムを証明付きでビルドして実行します。

```sh
echo hello | bazel run //tests/programs/cat
```

最初のビルドでは論理と標準ライブラリの証明が検査されるので、12 コアで 5 分ほどかかります。

## 1.3 三つのビルドの仕方

| コマンド | 証明 | 用途 |
|---|---|---|
| `bazel build //PKG:NAME` | すべて検査する。一つでも通らなければ失敗 | 仕上げ。exit 0 なら検証済み |
| `bazel run //PKG:NAME.dev` | 変わった部分だけ検査し、残ったゴールを表示する。合否の判定は出さない | 証明を書いている最中 |
| `build/rattle build --unproved ...` | 検査しない。何も保証しない | とにかく動かしたいとき |

`.dev` は AnTT の `antt check --allow-holes` に当たり、`-- --only PREFIX` を付けると一部の関数だけを検査します。

## 1.4 自分の Bazel モジュールを作る

自分のコードは Rattle のリポジトリの外に置けます。[`rattle/tests/outside`](https://github.com/anthropics/rattle/tree/main/rattle/tests/outside) がその雛形です。第 17 章の [`crates/`](../crates) もこの形をとっています。

```
myproj/
├── .bazelversion        # rattle/tests/outside/.bazelversion をコピー
├── .bazelrc
├── MODULE.bazel
└── hello/
    ├── BUILD.bazel
    └── src/main.rt
```

`MODULE.bazel` には、`rattle/` フォルダの場所を書きます。ファイル名は `MODULE.bazel` です。名前が違うと、Bazel は `must be invoked from within a workspace` というエラーで止まります。

```python
bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = "/path/to/repo/rattle",
)
```

`/path/to/repo` は Rattle のリポジトリの場所で、`path` にはその中の `rattle/` フォルダ（`bazel/` や `library/` があるフォルダ）を書きます。1.2 で作った `build/rattle`（コンパイラの実行ファイル）ではありません。たとえば、リポジトリを `/home/you/rattle` に置いたなら `/home/you/rattle/rattle` です。

`.bazelrc` は Rattle 側の利用者設定を読み込みます。

```
try-import /path/to/repo/rattle/user.bazelrc
```

`user.bazelrc` は、自分で設定を書いたときにだけできるファイルです。なくても `try-import` は何もせずに進みます。

`hello/src/main.rt` には、まず何もしないプログラムを書きます。

```rust
fn main() {}
```

各クレートの `BUILD.bazel` では、ラベルを `@rattle//...` と書きます。

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "hello",
    deps = ["@rattle//library/std"],
)
```

ルールの `name` がそのままクレート名になります。ルートは `src/main.rt`（バイナリ）か `src/lib.rt`（ライブラリ）です。

`myproj/` で次を実行し、exit 0 で終われば完了です。最初は標準ライブラリの証明が検査されるので、数分かかります。

```sh
cd myproj
bazel build //hello
./bazel-bin/hello/hello
```

## 1.5 クレートのフォルダ構成

これから何度も出てくる構成です。

| パス | 中身 | 書く言語 |
|---|---|---|
| `src/` | コードと契約 | Rattle（`.rt`。契約のないコードは `.rs` も可） |
| `specs/` | 契約が使う定義（仕様） | AnTT |
| `proofs/` | 証明 | AnTT |
| `BUILD.bazel` | `rattle_library` か `rattle_binary` | Starlark |

クレートが何を約束しているかを知るには、`src/` の契約と `specs/` を読めば足ります。`proofs/` は AnTT が検査するので、読まなくても信頼できます。この分担が、Rattle で証明を書くときの基本です。
