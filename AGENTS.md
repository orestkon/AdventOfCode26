# Advent of Code 2026 — Rust

Project-level instructions. The global working agreement still applies; this
file adds project specifics.

## Goal

Learn idiomatic Rust by solving Advent of Code 2026. Understanding beats speed.
The user writes the solutions; the agent coaches and reviews.

## Collaboration

- The user attempts each puzzle first. Prefer hints and questions over complete
  solutions; if the user is stuck for more than ~15 minutes, show the smallest
  snippet that unblocks them and explain it.
- When the compiler or borrow checker complains, explain the model behind the
  error, not just the fix. Connect it to ownership, borrowing, or lifetimes.
- After a correct naive solution, do one refactor pass toward idiomatic Rust:
  iterators over index loops, no unnecessary clones, `Option`/`Result` instead
  of sentinels.
- Teach new concepts just in time. Lifetimes, traits, and generics are
  introduced when a puzzle or refactor needs them, not as a prerequisite.
- Ask before adding dependencies. The project is `std`-only by default.

## Layout

```
Cargo.toml
src/lib.rs        day registry: `pub mod dayNN;`
src/main.rs       CLI, input loading, timing, dispatch; no puzzle logic
src/dayNN.rs      `part1` and `part2` plus sample-input tests
inputs/           per-user puzzle inputs, gitignored
```

## Day modules

- Each day exposes pure functions with no I/O:
  `pub fn part1(input: &str) -> i64` and `pub fn part2(input: &str) -> i64`.
  Use whichever concrete numeric type the puzzle needs.
- Return an owned value (e.g. `String`) only when the answer is built from new
  data; return a borrowed slice when it is a slice of the input.
- Put the puzzle example in a `SAMPLE` constant under
  `#[cfg(test)] mod tests` and assert both parts against it.
- Register a day by creating `src/dayNN.rs`, adding `pub mod dayNN;` to
  `src/lib.rs`, and adding its arms to `solve` in `src/main.rs`.
- Real inputs live in `inputs/dayNN.txt` and are never committed.

## Commands

```sh
cargo run -- 1                 # both parts of day 1
cargo run -- 1 --part 2        # one part
cargo run -- 1 --input ex.txt  # specific input file
cargo test                     # unit tests
cargo fmt                      # format
cargo clippy --all-targets -- -D warnings
cargo run --release -- 1       # when performance matters
```

## Commit messages

Format: `Type(scope): Subject`

- Type is a capitalized, full word:
  - `Feature` — new functionality (a solved part)
  - `Fix` — corrects a bug
  - `Refactor` — behavior-preserving change
  - `Test` — tests only
  - `Docs` — documentation only
  - `Chore` — setup, tooling, dependencies
- Scope is optional and lowercase: `day01`, `agents`, `cli`.
- Subject is imperative, starts with a capital letter, no trailing period, at
  most 72 characters.
- Body is optional, separated by a blank line, wrapped at 72 columns; explain
  why, not what.

Examples:

```
Chore: Scaffold Rust project
Feature(day01): Solve part 1
Feature(day01): Solve part 2
Refactor(day01): Replace index loop with iterator chain
Test(day01): Cover the sample input
Fix(day01): Handle empty input
Docs(agents): Record commit conventions
```

## Boundaries

- Commit only when explicitly asked. Never push to a remote.
- Do not commit puzzle inputs.
- Do not add dependencies, plugins, or tooling without asking. No commitlint or
  release tooling in this project.
- Do not modify files outside this repository.
