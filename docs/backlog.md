# Backlog

Puzzles left unfinished, with enough context to resume without re-deriving the
approach. Solved parts live in the day modules; this file tracks only what is
missing.

- [ ] Day 09 — part 2: complete every damaged trace into one closed circuit.

## Day 09 — Peaceful Parlor

- **Part 1**: solved (`Feature(day09): Solve part 1`).
- **Part 2**: NOT SOLVED — see `src/day09.rs` header.
- **Goal**: repair every damaged trace so all traces form a single closed
  circuit, then print the total print time.
- **Approach** (validated against both examples, not yet in Rust):
  - model the board as a Hamiltonian cycle over all non-`#` cells: degree 2
    everywhere and exactly one component;
  - keep a full 6-bit candidate-shape domain per cell (part 1's
    `Damaged => Optional` shortcut is not enough);
  - run arc-consistency over those domains;
  - build a DSU over forced edges; an undecided edge inside a component that
    is not the whole board closes a sub-loop, so forbid it — allow only the
    final spanning close;
  - iterate to a fixpoint, verify a single cycle, then reuse the cost sum.
- **Known checks**: `SAMPLE` -> 662985, `LARGE` -> 2663193.
