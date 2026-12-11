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

## Coaching protocol

How day-to-day puzzle work runs. The global rules still apply.

1. The user states the algorithm before writing code; review the algorithm,
   not just the implementation.
2. Name one or two *shape constraints* for the day before the user starts
   (e.g. "no index loops", "no bool flags", "nothing cloned") and grade the
   result against them. A constraint is falsifiable; "be idiomatic" is not.
3. The user writes the sample tests before the solution; review the tests
   first.
4. After green, one mandated refactor with a named goal. Green stays green.
5. Point at the idiom and the relevant std module rather than pasting the fix,
   unless the user asks for the snippet or has been stuck for ~15 minutes.
6. Record each day's new concepts in `docs/rust-log.md`, one line per concept,
   phrased so it would be true on a different puzzle. Read that file at the
   start of a day to see what is already logged.
7. Gate every commit: `cargo test`, `cargo clippy --all-targets -- -D warnings`,
   `cargo fmt`. One commit per intent.

## Working method

- Contract before body: write the function signature and the failing test
  first. No implementation before the test exists.
- Implement in 5–10 line slices, compiling after each slice.
- Never plan or hand over more than ~30 lines at once; decompose instead.
- Keep context on disk (tests, doc comments, the rust-log), not in working
  memory.

## Layout

```
Cargo.toml
src/lib.rs        day registry: `pub mod dayNN;`
src/main.rs       CLI, input loading, timing, dispatch; no puzzle logic
src/dayNN.rs      `part1` and `part2` plus sample-input tests
inputs/           per-user puzzle inputs, gitignored
docs/rust-log.md  concept log, one line per concept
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
