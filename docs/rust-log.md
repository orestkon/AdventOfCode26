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
