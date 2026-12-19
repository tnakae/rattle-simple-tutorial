# Chapter 8 The AnTT check loop

> 日本語版はこちら → [第 8 章 AnTT の検査ループ](../docs_ja/08-antt-loop.md)

Chapter 7 taught you to read AnTT. In this chapter you run the checker `antt` for real, and learn the routine for finding out whether what you wrote is accepted, and where it is wrong.

Two things to keep in mind:

- **A proposition is a type, and a proof is a value of that type.** `2 + 2 ≡ 4` is a type, and its proof `refl` is a value of it (chapter 7, 7.9).
- **There are no tactic scripts.** `omega` and `grind` are also kinds of terms, placed where a proof belongs.

From this chapter on you use the bundled [`antt/`](../antt) project. `Reading.antt` from chapter 7 can be checked the way this chapter describes too.

Matched against Rust:

| Rust (Cargo) | AnTT |
|---|---|
| `Cargo.toml` | `antt-project.json` |
| a crate | a library (named by `"name"`) |
| `src/lib.rs` | `src/Lib.antt` (the root module) |
| `mod foo;` | `pub mod Foo` |
| `use crate::foo::bar;` | `from tutorial.Foo use bar` |
| dependencies | libraries listed in `"mounts"` (`std` and `native`) |
| `cargo check` | `antt check src` |

## 8.1 Making a project

```
antt/
├── antt-project.json
└── src/
    ├── Lib.antt        # the root module
    └── Hello.antt
```

`antt-project.json` says where the standard library (`std`) and the native implementation of the natural numbers (`native`) are. The paths assume the Rattle repository is at `../rattle`. Using `omega` and `grind` needs `"native-extensions": ["nat"]`.

```json
{"name": "tutorial", "mounts": {"std": "../../rattle/antt/lib", "native": "../../rattle/antt/lib/native"}, "native-extensions": ["nat"]}
```

A file becomes a module only when its parent module names it with `mod`. Write this line in `src/Lib.antt`.

```antt
pub mod Hello
```

## 8.2 Copying out: a first definition and proof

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

What each part means:

- `from M use a, b`: imports names from the module `M`. **An AnTT file imports nothing automatically.** You `use` even `ℕ` and `≡` yourself.
- `◌+◌`: the name of the binary operator `+` (Agda's `_+_`). `◌` marks where an argument goes.
- `double : ℕ → ℕ` is the type signature, and `double n = n + n` below it is the definition (a clause).
- `double-two : double 2 ≡ 4` is the proposition "`double 2` equals `4`", and its proof is `refl` (both sides compute to the same thing).
- `unfolding double`: **by default, the insides of an AnTT definition are hidden from its users.** This line lets `double` be expanded, inside this proof only.

Note that names may contain `-` (`double-two` is one name). That is why `a+b` is read as one name. Always put spaces around operators.

## 8.3 Checking

```sh
cd antt                  # antt/ in this tutorial
antt check src                      # finishing: exit 0 if there are no holes and no errors
antt check --allow-holes src/Hello.antt   # while working: the goals and errors of one file
antt nf src/Hello.antt answer       # compute a definition → 42
antt type src/Hello.antt double     # show a type → ℕ → ℕ
```

The exit status is 0 for accepted, 1 for rejected, 2 for a mistake in how it was called, and 3 for a limit reached.

## 8.4 Reading errors

Delete the line `unfolding double` and check, and it is rejected like this.

```
src/Hello.antt:8:14: TypeMismatch: in `double-two`: write the line `unfolding double` under the signature, as its one such line: a trial run with it got past this refusal
  `double` does not unfold here: ...
  expected type `double 2 ≡ 4`, but this has type `double 2 ≡ double 2`
```

**The first sentence of an AnTT error often says how to fix it**, so read that first. Here it says "write `unfolding double` under the signature; a trial run with that line added went through".

Another common one is a forgotten import. Forget to `use` `refl`, and you get `ConstructorOfWrongType`, which tells you to import `refl` from the module that has `≡`.

## 8.5 Writing proofs interactively with holes `?`

AnTT has no `sorry`. Instead you write a **hole** `?` (or a named one, `?name`) and check with `--allow-holes`. That shows what must be proved at that spot (the goal) and the variables you can use there (the context).

Try writing a proof that is only holes, about `sum` (the total of a list), defined in chapter 9. After copying out `Basics.antt` from chapter 9, make `src/Holes.antt` and add `pub mod Holes` to `Lib.antt` (delete both when you have finished trying).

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

Right of `⊢` is the goal, and the lines above are the context. `(computed: ...)` is the form after the definitions have been computed and simplified. You can read the goal of `?step` as: given the induction hypothesis `sum (xs ++ ys) ≡ sum xs + sum ys`, adding `x +` to both sides shows it. Chapters 10 and 11 fill in the rest.

The routine, in short:

1. Write the signature, and make the body `?`
2. Check, and read the goal after `⊢`
3. Fill it in a little at a time from the outside, leaving named holes where you aren't sure yet
4. It is finished when `antt check src` exits with 0

## Try it

1. What error do you get if you change the `4` in `double-two` to `5`?
2. Remove `refl` from `from std.Path use refl, ◌≡◌`, and read the first sentence of the error.
