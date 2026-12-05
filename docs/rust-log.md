# Rust concept log

Progress is measured by concepts I can reach for without looking them up.

## 2026-12-04 — day 04

- `Vec::new()` has len 0; `vec![x; n]` takes a runtime length. An array's
  length is part of its type, so `[x; n]` needs a constant.
- `From` impls exist only for infallible, platform-independent conversions,
  hence no `From<usize> for i64`. `as` when the bounds are provable,
  `try_from` when the value comes from outside.
- A borrow needs an owner: `&[u8]` cannot point into a temporary `String`
  (E0716).
- `match` arms destructure, they don't compare; `Some(c) => {}` matches any
  value, guards add the condition.
- `Iterator::find` short-circuits and replaces a flag plus a `break`.
- `break` inside a `match` arm breaks the enclosing loop.
- `unwrap_or` with a fallback that can never fire turns a broken invariant
  into a silently wrong answer. When the fallback is unreachable, `expect`
  states why and turns the bug into a panic.

## 2026-12-05 — day 05

- `From`/`TryFrom` are for structural conversions between numeric types;
  text to number goes through `FromStr`, i.e. `str::parse`, which returns a
  `Result`. A parse that can fail is not a reason to reach for `try_from`.
- An enum variant is a value constructor, not a type: `Button::Digit(3)` is
  a value of type `Button`, and payload types sit in the parentheses, not
  after a colon. An enum removes the states a flat struct could still
  represent.
- The `= help:` block on an unsatisfied trait bound lists the impls that do
  exist; read it as the trait's scope.
- `HashSet`/`BTreeSet` live in `std::collections`, not the prelude.
  `HashSet::from([x])` seeds from an array; there is no `from(x)` for one
  element.
- `#[derive(Copy)]` makes assignment copy instead of move, which is why
  `for &button in &buttons` hands `apply` a `Button` rather than a
  `&Button`.
- A variable declared before a loop is moved into its destination on the
  first iteration and is dead for the second; per-iteration state belongs
  inside the body.
- You cannot insert into a collection you are iterating; build `next` and
  reassign (E0502).
- "At most N presses" is the union across rounds, and N is data
  (`0..depth`), not the number of nested loops.
- A green test does not prove the reasoning: on these inputs every search
  formulation agrees, because 0 is a fixed point of several buttons, so the
  sample cannot tell them apart.
