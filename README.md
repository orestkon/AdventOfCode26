# AdventOfCode26
Playing advent of code in Rust

## Usage

```sh
cargo run -- 1                 # run both parts of day 1
cargo run -- 1 --part 2        # run only part 2
cargo run -- 1 --input ex.txt  # run against a specific file
```

Puzzle inputs are not committed; put them in `inputs/dayNN.txt`.

## Progress

Unfinished puzzles are listed in [docs/backlog.md](docs/backlog.md).

## Adding a day

1. Create `src/dayNN.rs` with `pub fn part1(input: &str) -> i64` and `part2`.
2. Register it in `src/lib.rs`: `pub mod dayNN;`.
3. Add its two arms to `solve` in `src/main.rs`.
4. Add sample-input tests under `#[cfg(test)] mod tests` in the day module.

Checks: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

