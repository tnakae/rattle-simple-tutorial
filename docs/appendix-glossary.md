# Appendix Glossary

> 日本語版はこちら → [付録 用語集](../docs_ja/appendix-glossary.md)

The terms used in this tutorial, grouped **by field** rather than alphabetically. The number in parentheses is the section or chapter that first explains the term in detail.

## Rust terms

| Term | Meaning |
|---|---|
| ownership | the rule that every value has exactly one owner (a variable) (3.1) |
| move | passing ownership on by assignment or as an argument. The old variable can no longer be used (3.1) |
| borrow | lending a value. `&T` only reads, and `&mut T` may change it (3.2) |
| borrow checker | the part of the compiler that checks the rules of borrowing (3.2) |
| drop | cleaning up a value that goes out of scope (3.1) |
| `Copy` | a type that is copied on assignment, such as integers and `bool` (3.1) |
| struct | a type made of named fields (3.3) |
| enum, variant | a type that is one of several shapes, and each of those shapes (3.4) |
| `Option`, `Result` | enums that say "the value may be missing" and "it may fail" (3.5, 3.6) |
| slice | part or all of a sequence, borrowed: `&[T]` (4.1) |
| trait | a promise that a type has certain operations (4.2) |
| generics, trait bound | code that takes types as arguments, and the condition `T: Score` put on such a type (4.3) |
| closure | a function with no name, `\|x\| e` (4.4) |
| macro | something that generates code, with a name ending in `!`, such as `println!` (2.1) |
| attribute | an annotation on an item, such as `#[derive(Debug)]`. `#![...]` applies to the whole file (3.3) |
| panic | ending the program abnormally (2.3) |

## Rattle terms

| Term | Meaning |
|---|---|
| Rust dialect | `#![dialect(Rust)]`, a mode in which Rattle treats code under Rust's conventions. Only safety is proved (chapter 5) |
| plain Rattle | Rattle without the dialect. Operations create proof obligations, and contracts can be written (chapter 6) |
| contract | a function's declaration of what it assumes and what it guarantees: `requires` and `ensures` (chapters 6, 13) |
| precondition (`requires`) | a condition the caller has to prove (6.2) |
| postcondition (`ensures`) | a condition that holds when the function returns. `result` is the result (chapter 13) |
| `#[total]` | the promise that it doesn't panic and always stops (6.4) |
| linear type | a type whose values must be used up exactly once. The default in plain Rattle (6.3) |
| ghost (`ghost`) | fields, members and imports that exist only in proofs (chapter 15) |
| model (`Model`) | what a type is seen as inside contracts (chapter 15) |
| type invariant | a condition every value of a type meets, written as a ghost field (chapter 15) |
| goal | a proposition the compiler leaves to be proved, such as `returns` or `overflow_add-count` (chapter 13) |
| `needs`, `given` | the generated record type of all the goals, and the record type through which invariants and the like are given (chapters 13, 14) |
| `known` | the bundle of facts known up to the point of a goal (chapter 13) |
| loop invariant | a fact that holds at the head of a loop every time (chapter 14) |
| measure | a natural number that goes down with every iteration, used to prove a loop stops (chapter 14) |
| default tactic (`default_tactic`) | the tactic tried automatically on goals you haven't answered (chapter 13) |
| `specs/` | the folder of definitions (specifications) the contracts use, written in AnTT (chapter 13) |
| `proofs/` | the folder of proofs, written in AnTT (chapter 13) |
| `.dev` | the target used while writing proofs: it checks only what changed and shows the goals left (1.3) |
| verdict | the result, verified, that you get when every proof goes through (1.3) |

## AnTT terms

| Term | Meaning |
|---|---|
| proof checker | a tool where a machine checks that the proofs you wrote are right (chapter 7) |
| proposition | a claim that may be true. AnTT treats it as a type (7.9) |
| proof | a value whose type is a proposition (7.9) |
| dependent type | a type that depends on a value, as in `(n : ℕ) → n + 0 ≡ n`, where the type after uses an earlier argument (7.6, 7.9) |
| clause | one line of a definition, such as `add a b = a + b` (7.2) |
| constructor | each shape of a `data` type: `zero`, `suc`, `[]`, `◌∷◌` and so on (9.5) |
| implicit argument | an argument inferred without the caller writing it, such as `{A : Type 0}` (7.7) |
| level, universe | the 0, 1 of `Type 0`, `Type 1`, and the collection of types `Type ℓ` (7.8) |
| `unfolding` | the line that makes a definition's insides visible within that proof (8.4) |
| `abbrev`, `unfoldable` | a definition whose insides are always visible, and one whose insides can be shown with `unfolding` (9.3) |
| hole | `?` or `?name`. An unfinished part, for which the goal is shown (8.5) |
| goal (AnTT) | the proposition to prove at the place of a hole, shown right of `⊢` (8.5, 10.3) |
| context | the variables and hypotheses usable at the place of a hole, shown above `⊢` (8.5) |
| induction | proving by writing one clause per case and using the recursive call as a hypothesis (10.3) |
| structural recursion | recursion that calls itself only on part of its argument. The only recursion AnTT allows (9.4) |
| tactic | a term that builds a proof automatically: `omega`, `grind`, `grind_qf` and others (chapter 11) |
| `refl` | the proof that both sides compute to the same thing (7.10) |
| path | what AnTT's equality `≡` really is (cubical type theory). Day to day you can think of it as equality (10.1) |
| fuel | a limit on the number of steps, passed in for repetition that structural recursion can't express (17.2) |
