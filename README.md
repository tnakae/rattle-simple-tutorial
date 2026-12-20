# Learning Rattle and AnTT by copying out code

> 日本語版はこちら → [README_ja.md](README_ja.md)

Rattle is a Rust-like language whose contracts (`requires` / `ensures`) and proofs are written in a proof assistant called AnTT. In this tutorial you type in short pieces of code by hand (copy them out) and work forward by reading what the checkers say. At the end you build, from scratch and on a small example, the same structure as `rattle/examples/ray_tracer`: algorithm, specification and implementation connected by proofs.

No prior Rust or proof-assistant experience is assumed. Chapters 2 to 4 teach the Rust you need, and chapter 7 teaches how to read AnTT, with a comparison to Lean 4 for those who know it.

The material this is based on is listed below. When you are unsure of a detail, look there.

| Material | Where |
|---|---|
| Rattle's guide and reference | [`rattle/docs/GUIDE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md), [`rattle/docs/REFERENCE.md`](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md) |
| The AnTT primer | [`antt/docs/primer.md`](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md) and `primer-*.md` |
| Small programs with proofs | [`rattle/tests/programs`](https://github.com/anthropics/rattle/blob/main/rattle/tests/programs/README.md) |
| First programs, without proofs | [`rattle/tests/first_programs`](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs) |
| The essentials of writing each | [`skills/rattle/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/rattle/SKILL.md), [`skills/antt/SKILL.md`](https://github.com/anthropics/rattle/blob/main/skills/antt/SKILL.md) |

## Directory layout

This repository expects [the Rattle repository](https://github.com/anthropics/rattle) to sit **next to it, under the name `rattle`**. The configuration files of the bundled code refer to it by the relative path `../rattle`.

```
work/
├── rattle/                     # git clone https://github.com/anthropics/rattle
│   ├── antt/                   #   AnTT and its standard library (antt/lib)
│   └── rattle/                 #   the Rattle compiler and libraries
└── rattle-simple-tutorial/     # this repository
    ├── README.md               #   the table of contents, in English (this file)
    ├── README_ja.md            #   the table of contents, in Japanese
    ├── docs/                   #   the chapters in English (01-setup.md to 17-roots.md, and the appendix)
    ├── docs_ja/                #   the chapters in Japanese
    ├── rust/                   #   the Rust examples of chapters 2–4 (run with cargo)
    ├── antt/                   #   the AnTT project of chapters 7–12
    ├── lean/                   #   the comparison with Lean 4 in chapter 7 (optional)
    └── crates/                 #   the Bazel module of chapter 17 (roots / isqrt / app)
```

If you put it somewhere else, change the paths in these files.

| File | What it points to |
|---|---|
| `antt/antt-project.json` | `../../rattle/antt/lib`, `../../rattle/antt/lib/native` |
| `crates/roots/antt-project.json` | `../../../rattle/antt/lib`, `../../../rattle/antt/lib/native` |
| `crates/MODULE.bazel` | `../../rattle/rattle` |
| `crates/.bazelrc` | `../../rattle/rattle/user.bazelrc` |

Links from the text to files in the Rattle repository point at its `main` branch on GitHub.

## Contents

### Part I From Rust syntax to Rattle

The code part of Rattle uses Rust syntax as it is, so you first learn as much Rust as you need. Each section has an "In Rattle" box that shows how Rattle differs. If you know Rust, you can start at chapter 5.

1. [Setting up](docs/01-setup.md): Rust, AnTT and Rattle
2. [Rust basics 1: values, variables, types, functions and control flow](docs/02-rust-basics.md)
3. [Rust basics 2: ownership, borrowing, structs and enums](docs/03-rust-ownership.md)
4. [Rust basics 3: Vec, slices, traits, generics and closures](docs/04-rust-collections.md)
5. [A first program in the Rust dialect](docs/05-rust-dialect.md): running `hello` and `rpn` with Rattle
6. [How Rattle differs from Rust](docs/06-plain-rattle.md): tables of the added syntax, proof obligations, linear types and `#[total]`

### Part II AnTT basics and theorem proving

7. [Reading AnTT](docs/07-antt-reading.md): symbols, function types, reading propositions, and a comparison with Lean 4
8. [The AnTT check loop](docs/08-antt-loop.md): projects, `antt check` and holes `?`
9. [Data types and functions](docs/09-antt-data.md): `ℕ`, `List`, `data`, `record`, `unfolding`, `unfoldable` and `abbrev`
10. [Equality and induction](docs/10-antt-proofs.md): `refl`, `sym`, `∙`, `ap` and `rw`, with a demonstration of filling holes one step at a time
11. [Tactics](docs/11-antt-tactics.md): `omega`, `grind`, `grind_qf` and `absurd`
12. [Writing specifications](docs/12-antt-specs.md): predicates, relations, existence and uniqueness

### Part III Building crates from `src/`, `specs/` and `proofs/`

13. [A first contract and proof](docs/13-first-contract.md): `max` and `larger`, `needs` and `known`
14. [Loops and invariants](docs/14-loops.md): `proofs/Invariants.antt`, measures and the default tactic
15. [Type invariants, models and proofs across crates](docs/15-models-and-crates.md): `Model`, ghost fields and the claim of `main`

### Part IV Connecting algorithm, specification and implementation by proofs

16. [Reading the three layers of ray_tracer](docs/16-ray-tracer.md): the equation, the specification, the implementations, and two theorems
17. [Building three small layers: the integer square root](docs/17-roots.md): `roots` (specification and algorithms), `isqrt` (implementation) and `app` (the claim)

### Appendix

- [Glossary](docs/appendix-glossary.md)
- The symbols and how to type them: [chapter 7, 7.1](docs/07-antt-reading.md#71-the-symbols-and-how-to-type-them)

## The bundled code

| Folder | What it holds | What has been checked |
|---|---|---|
| [`rust/`](rust) | the Rust examples of chapters 2–4. Run with `cargo run --example NAME` | all run with Rust 1.100, and their output is quoted in the text |
| [`antt/`](antt) | the AnTT code of chapters 7–12, a project of its own checked with `antt check src` | confirmed to be accepted in full by `antt check src` |
| [`lean/`](lean) | the comparison with Lean 4 in chapter 7 | checked with `lean Compare.lean` (Lean 4.37.1) |
| [`crates/roots/specs`](crates/roots/specs/Lib.antt) | the specification, algorithms and theorems of chapter 17 | confirmed with `antt check specs` |
| the `.rt` files and `proofs/` in [`crates/`](crates) | the Rattle implementation of chapter 17 and its proofs | checked by the Rattle compiler on x86-64 Linux with the steps of chapter 17, 17.6 (`bazel build` exits with 0, and `app` exits with status 42) |

The Rattle code from chapter 5 on is, as a rule, quoted from files whose proofs go through in the CI of the Rattle repository (`rattle/tests/...`), and the source of each quotation is given. The code to copy out in chapters 5, 13, 14 and 15 has also been built, proofs included, on x86-64 Linux in an outside module (chapter 1, 1.4) put together as the text says.

The code comments are in English in both language versions, so that what you type matches the files.

## How to work through it

- Type the code in rather than pasting it. Typing symbols such as `→`, `≡`, `λ` and `ℕ` is part of the practice (chapter 7, 7.1 shows how).
- The "Try it" exercises in each chapter break things on purpose to see how the checkers react. Seeing wrong code rejected matters as much as seeing right code accepted.
- Chapters 2–4 (Rust) and 7–12 (AnTT) run on a Mac or on Linux. Rattle supports x86-64 Linux only, so do the Rattle builds of chapters 5 and 6 and of Parts III and IV on a Linux machine.

## Sources and license

This tutorial quotes code from [the Rattle repository](https://github.com/anthropics/rattle) (`rattle/tests/programs`, `rattle/tests/first_programs`, `rattle/docs`, `skills/` and `rattle/examples/ray_tracer`), which is licensed under the [Apache License 2.0](https://github.com/anthropics/rattle/blob/main/LICENSE). Each quotation names the file it comes from.
