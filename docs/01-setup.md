# Chapter 1 Setting up

> 日本語版はこちら → [第 1 章 環境を用意する](../docs_ja/01-setup.md)

These are the tools this tutorial uses.

| Tool | What it does | Chapters | Where it runs |
|---|---|---|---|
| Rust (`cargo`) | The ordinary Rust compiler, for practising Rust syntax | 2–4 | anywhere (a Mac too) |
| `antt` | The AnTT checker. It checks definitions and proofs | 7–12, and `specs/` in 17 | anywhere (a Mac too) |
| `rattle` and its Bazel rules | The Rattle compiler. It makes proof goals from code, checks them with AnTT, and produces executables | 5, 6, 13–17 | x86-64 Linux (AVX2), 16 GiB of memory or more |
| Lean 4 (optional) | For the comparison in chapter 7 | 7.11 | anywhere |

Rattle supports **x86-64 Linux only** ([`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#limitations)). Building the compiler, checking proofs and running the executables all happen on Linux. On a Mac (Apple silicon included), work through the Rust, AnTT and Lean chapters (2–4, 7–12, and `specs/` in 17), and do the Rattle parts on a Linux machine or a remote one.

## 1.0 Installing Rust (everyone)

Follow the steps at [rustup](https://rustup.rs). Building AnTT needs Rust too, so everyone needs it.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo --version
cd rust                      # rust/ in this tutorial
cargo run --example e02_values
```

If it prints `3 apples cost 360 yen`, you are ready.

## 1.1 Building AnTT (everyone)

Run this in `antt/` of the Rattle repository (at `../rattle`, next to this tutorial; see "Directory layout" in the README).

```sh
cd ../rattle/antt        # antt/ in the Rattle repository
cargo build --release -p antt
./target/release/antt --help
```

The release build optimizes everything together (`lto = "fat"`, `codegen-units = 1`), so it takes about ten minutes (about nine and a half on a 32-core x86-64 Linux machine). The last step, compiling `antt` itself, uses a single core and may look stuck; let it run.

You are done when `../rattle/antt/target/release/antt` exists. From here on it is written as `antt`, assuming it is on your `PATH`.

> On a Mac, every run prints a note that the cache is not used because `/proc/self/exe` can't be opened. It does not affect the results.

## 1.2 Building the Rattle compiler (Linux)

As [`rattle/README.md`](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) explains, the compiler is written in Rattle itself and is bootstrapped from AnTT. It takes 4 to 6 hours on 12 cores and needs 32 GiB of memory.

```sh
cd ../rattle/rattle      # rattle/ in the Rattle repository
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh            # the result is build/rattle
```

Before you start, check whether `rattle/build/rattle` already exists. If it does, you can skip this step. Install [Bazelisk](https://bazel.build/install/bazelisk) under the name `bazel`.

To check that everything works, build and run, with proofs, a program that copies its input to its output.

```sh
echo hello | bazel run //tests/programs/cat
```

The first build checks the proofs of the logic and the standard library, which takes about 5 minutes on 12 cores.

## 1.3 Three ways to build

| Command | Proofs | Use it for |
|---|---|---|
| `bazel build //PKG:NAME` | All are checked. It fails if any doesn't go through | finishing. Exit status 0 means verified |
| `bazel run //PKG:NAME.dev` | Only what changed is checked, and the goals left are shown. It gives no pass or fail | while you write proofs |
| `build/rattle build --unproved ...` | None are checked. Nothing is guaranteed | when you just want it to run |

`.dev` is the counterpart of AnTT's `antt check --allow-holes`. With `-- --only PREFIX` it checks only some of the functions.

## 1.4 Making your own Bazel module

Your code can live outside the Rattle repository. [`rattle/tests/outside`](https://github.com/anthropics/rattle/tree/main/rattle/tests/outside) is the template. [`crates/`](../crates) in chapter 17 takes this shape too.

```
myproj/
├── .bazelversion        # copied from rattle/tests/outside/.bazelversion
├── .bazelrc
├── MODULE.bazel
└── hello/
    ├── BUILD.bazel
    └── src/main.rt
```

`MODULE.bazel` says where the `rattle/` folder is. The file must be named `MODULE.bazel`; with any other name, Bazel stops with `must be invoked from within a workspace`.

```python
bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = "/path/to/repo/rattle",
)
```

`/path/to/repo` is where the Rattle repository is, and `path` names the `rattle/` folder inside it (the one holding `bazel/` and `library/`). It is not `build/rattle`, the compiler binary from 1.2. For example, if the repository is at `/home/you/rattle`, write `/home/you/rattle/rattle`.

`.bazelrc` reads the user settings on the Rattle side.

```
try-import /path/to/repo/rattle/user.bazelrc
```

`user.bazelrc` exists only if you have written settings of your own. When it is missing, `try-import` does nothing and goes on.

In `hello/src/main.rt`, start with a program that does nothing.

```rust
fn main() {}
```

In each crate's `BUILD.bazel`, labels are written `@rattle//...`.

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "hello",
    deps = ["@rattle//library/std"],
)
```

The rule's `name` is the crate's name. The root is `src/main.rt` (a binary) or `src/lib.rt` (a library).

Run the following in `myproj/`. If it exits 0, you are done. The first build checks the proofs of the standard library, so it takes a few minutes.

```sh
cd myproj
bazel build //hello
./bazel-bin/hello/hello
```

## 1.5 The folders of a crate

You will see this layout again and again.

| Path | What it holds | Language |
|---|---|---|
| `src/` | code and contracts | Rattle (`.rt`; code with no contracts may also be `.rs`) |
| `specs/` | the definitions (specifications) the contracts use | AnTT |
| `proofs/` | proofs | AnTT |
| `BUILD.bazel` | `rattle_library` or `rattle_binary` | Starlark |

To learn what a crate promises, reading the contracts in `src/` and `specs/` is enough. AnTT checks `proofs/`, so you can trust it without reading it. This division of labour is the basis of writing proofs in Rattle.
