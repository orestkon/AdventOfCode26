# Rust concept log

Progress is measured by concepts I can reach for without looking them up.
Entries are of two kinds — Rust language mechanics, and problem-shape insights
that will recur on other puzzles — because the second kind is the one the
compiler will never teach.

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
- `HashSet::insert` returns `bool`: whether the value was new. That one
  return makes a worklist search six lines — the insert is both the visited
  check and the decision to enqueue. No `changed` flag, no rescan.
- A closure search terminates because the state space is finite, bounded by
  the puzzle's own limit (four digits). "Any number of presses" is
  reachability, not an unbounded loop, so no depth and no early exit.
- The difference between parts was the *walk*, not the press: one shared
  `press_button` plus a bounded round loop, or the same press under a
  worklist. Duplicating the walk is cheaper than unifying it.
- `-D warnings` promotes an unused private item to a build error, so a
  helper only tests call is dead until its code path exists. Finish the
  feature; don't add `#[allow(dead_code)]`.

## 2026-12-06 — day 06

- A function that both reads and modifies a collection needs two passes:
  the scan's borrow and the mutation's borrow cannot be alive at once, so
  build the removal list first and mutate after. (Same rule as day 05's
  `next`/`reachable`.)
- `Option::iter()` yields zero or one items instead of failing, so a
  forgotten unwrap becomes a silent zero-or-one loop rather than an error;
  the type error then surfaces at the next call that uses the item.
- Two kinds of `None` need two treatments: `expect` when the miss would
  prove an invariant broken, `if let Some` when the state is one the
  algorithm genuinely visits every round.
- A non-capturing closure coerces to a plain `fn` pointer, so an array of
  `fn((i64, i64)) -> (i64, i64)` can be written as closures: no boxing, no
  trait objects, and the array stays `Copy`.
- Spreading a structure from local constraints: seed a rigid 2x2 from a
  vertex whose degree is unique, then assign any light whose placed
  neighbours leave it exactly one free spot. A singleton candidate is a
  deduction, not a guess; `assert!(progress)` turns a stall into a panic
  instead of a hang.
- "Is this value already taken?" as `map.values().any(..)` is a scan on
  every lookup. A parallel `HashSet` of used values makes it O(1) and costs
  one insert per assignment.
- Three non-collinear points pin exactly one isometry, so one anchor fixes
  the offset and the other two are a boolean. Taking `.next()` then
  asserting the following `.next()` is `None` proves the choice was forced.
- A coordinate pair does not fit `i64`, so a part can return `String`: the
  "owned value when the answer is built from new data" case in this
  project's layout.

## 2026-12-07 — day 07

- Output lifetime elision applies to elided lifetimes inside type paths, not
  just to top-level `&`: `-> Vec<Rule>` silently means `Vec<Rule<'input>>`.
  The only signal is the `mismatched_lifetime_syntaxes` warning, which
  `-D warnings` turns into a gate failure, so write `Rule<'_>` or name it.
- An `enum` has fields on its variants, not on itself, so `.field` is a
  projection only a product type supports. A sum type needs a `match`, or
  the shared field moves up into a struct and the variants keep only the
  differences.
- `str::len()` counts bytes and `lines().count()` counts lines; two sides of
  an assertion must measure the same quantity. Derive the expected value
  from the data (`lines().count()`) so growing the sample cannot stale it.
- `Option::zip` is conjunction for two lookups and `or_else` is the lazy
  alternative; together they replace an `if let` ladder with one line per
  direction. `?` is the wrong tool inside such a chain: it abandons the whole
  function instead of trying the next direction.
- `HashMap`'s `[]` panics on a missing key and yields `&V`; `get` returns
  `Option<&V>`. There is no `undefined`-flavoured index: the two operations
  are the two semantics, so "may be absent" has to be spelled `get`.
- Prefixing every arm with `&` (`&Rule::At { .. }`) is a clippy lint,
  `match_ref_pats`. For a `Copy` scrutinee, `match *rule` gives the same
  by-value bindings; for a non-`Copy` one, drop the `&` and let match
  ergonomics bind by reference.
- Indexing one container twice hides disjointness from the borrow checker:
  `rows[r][c] -= factor * rows[p][c]` is E0502 even when `r != p`, because
  both accesses go through `IndexMut` on the same `Vec`. Clone the row, or
  reach for `split_at_mut`; the compiler reasons about accesses, not index
  values.
- `vec![value; n]` clones `value`, so nested `vec!` gives independent rows
  rather than `n` aliases of one. `Vec::new()` has length 0 and `IndexMut`
  panics instead of growing: the API that grows a collection is `entry`, not
  `[]`, which is why the map idiom does not carry over to a vector.

## 2026-12-08 — day 08

- `Chars` is a `DoubleEndedIterator` but not an `ExactSizeIterator`, and
  `Skip<I>` only forwards double-endedness when `I` is exact-size. So
  `skip(n).rev()` does not compile even though both halves look available;
  reverse a collected window, or `rev()` a short slice instead.
- `String` is not `Vec<char>`: there is no `iter()`, and every char access is a
  UTF-8 decode through `chars()`. `push` takes one `char`, `push_str` a `&str`,
  and `collect()` is what turns a chain of chars into either.
- Adapters are lazy and only reshape the type; the terminal `collect()` is the
  sole place the target type gets chosen. A `map` closure into `collect()` that
  exists for its side effect is a `for` loop spelled sideways.
- `str::len()` counts bytes while puzzle positions count characters, so a loop
  condition comparing `s.len()` to a char-derived limit is correct only under
  ASCII. Say which unit the comparison measures, or count `chars()`.
- A test per step localizes a failure that an end-to-end sample attributes to
  the whole chain: "the password is wrong" cannot say which step drifted, but
  "step 3 is `abcdeacbedc`" can.
- `push_str` cannot take a slice of the string it grows: the exclusive borrow
  and the argument's shared borrow overlap (E0502), and the rule is guarding a
  real hazard, since growth may reallocate while the source still points into
  the old buffer. Own the chunk first, then append it.
- A closed-form length is a contract, not a convention: the length after step
  `k` is `seed + k(k+1)/2`, and `k(k-1)/2` is `L(k-1)`. One step off shifted
  every mirror index by 2 and broke 50 of 71 sample positions, so formula
  errors do not stay at the edges, they replicate.
- An index is not a size. `1e14` is impossible to allocate and free to compute,
  so the part 2 fix was to stop building the sequence and map one position
  back through the mirrors until it landed in the seed.
- Doubling then bisecting finds an upper bound for a monotone predicate with no
  closed form, and the stated invariant (`L(lo) <= p < L(hi)`) is what makes
  the loop auditable. Prefer it to a `sqrt` plus a correction loop.
- Two implementations of one rule, simulated and arithmetic, agreeing over every
  sample position caught the formula bug that point assertions missed. When one
  path is obviously correct and the other is fast, sweep them against each
  other.
- A `- 1` present in one function and missing in its sibling is the signature of
  a duplicated conversion. Keep the 1-indexed to 0-indexed step in a single
  binding, next to any offset constant, and it cannot go missing twice.

## 2026-12-11 — day 10

- A `Vec` used as a BFS queue is a stack: `Vec::pop` is LIFO, so "mark on
  enqueue" still produces DFS discovery order. DFS depth equals graph distance
  only when the graph is a tree; one loop makes it overestimate. Use
  `VecDeque::pop_front` for FIFO.
- The visited set and the distance map are the same structure: `Option<u32>`
  per tile, `None` = no known distance. Setting it before the push is what
  prevents duplicates, so there is no separate `visited` set and no "move to
  visited" step.
- BFS stops when the frontier is empty, not when the visited count reaches the
  cell count; obstacles and unreachable areas are never visited.
- `usize::checked_add_signed` adds an `isize` delta and returns `Option<usize>`,
  so a `-1` at the edge becomes `None` instead of a cast plus a sign check.
- A `HashMap<Point, Option<u32>>` double-encodes absence: a missing key already
  means "unreachable". For a dense, bounded grid, index a `Vec`.
- In a raw string (`r"..."`) a backslash is literal, so `r"\` followed by a
  newline is a backslash and a newline, not a line continuation. Only ordinary
  strings treat `\` at end of line as continuation.
- `let mut answer = 1;` takes its type from what it is multiplied by, so a
  `u32` return makes the accumulator `u32` and the product panics on overflow
  in debug. Annotate the accumulator or convert at the boundary.
- Passing tests do not prove the algorithm: the input was a forest of trees and
  the sample product fit `u32`, so a DFS-vs-BFS bug and an overflow both stayed
  hidden until the real input ran.
- Minimum-cost assignment is bipartite matching, polynomial via the Hungarian
  algorithm or a bitmask DP over shelter subsets (`k * 2^k`); it is not
  NP-complete and not `k!` enumeration. Nearest-first greedy is globally worse
  when the first-served robot has the weaker claim on the contested shelter.
- A\* is Dijkstra ordered by `g + h`. Admissible means never overestimating the
  true remaining cost; consistent means `h(n) <= cost(n,m) + h(m)`, which
  implies admissibility and forbids reopening a popped node. `h = 0` is
  Dijkstra; an exact `h` expands almost nothing.
- A shared-instruction problem is a product automaton: the state is the tuple
  of every actor's position, one label moves all of them, blocked actors
  self-loop, and the shortest accepted word is a shortest path in the product.
  The actors are independent in the transition, not in the solution.
- `BinaryHeap` is a max-heap; `Reverse` turns it into a min-heap. It has no
  decrease-key, so push improved duplicates and discard stale entries on pop
  (`if g > best[state] { continue }`).
- A panic is a defined, catchable unwind that runs destructors; `abort` skips
  them and kills the process; unwinding across an FFI boundary is UB.
  `unreachable_unchecked` is a promise to the optimizer, not a check: violating
  it leaves the program with no semantics at all, which is worse than a panic.

## 2026-12-13 — day 11

- `fold`'s accumulator type is independent of the item type, which is what
  `reduce` cannot express: when the state and the elements differ, `fold`'s
  `init` is the only seed that can exist.
- A fold closure must *return* the next state, so a guarded update needs
  `else { state }`; there is no mutable binding to fall through to, and an
  `if` without `else` is `()`.
- "No gate" means "run": `Option::is_none_or` defaults a missing condition to
  `true`, while `if let Some(..)` silently skips every unconditional
  instruction.
- `Result::unwrap_or_else` takes `FnOnce(E) -> T` and `Option`'s takes
  `FnOnce() -> T`; the arity difference is E0593, and the error value is the
  one diagnostic the library has to offer.
- Slice patterns describe `[T]` / `[T; N]`, so they match `&[T]` but not
  `Vec<T>` or `slice::Iter` (E0529): `Deref` fires at coercion sites, and a
  `match` scrutinee is not one.
- Matching `&[&str]` binds `&&str` through match ergonomics; deref coercion
  hides the extra `&` at every call, and `match *head` is the spelling that
  yields `&str`.
- A returned value the caller drops is silent when the type is not
  `#[must_use]`: a pure function handing back new state needs `acc = ...`,
  where `Result`/`Option` would have warned.
- `{name:?}` selects `Debug` through inline capture, which accepts only a bare
  identifier — `{tokens[3]:?}` is a format-string error, so binding the value
  first is what makes it printable.

## 2026-12-14 — day 11, part 2

- Inverting a guarded instruction gives two *independent* pre-states, not a
  choice: the branch where it ran tests the gate on the mapped before-state,
  and the branch where it did not tests it on the value itself. `else if`
  collapses them and silently deletes valid paths.
- Cardinality and piece count grow at different rates: a set holding 1.4e14
  integers can have 1.2e5 maximal runs. When the answer dwarfs memory, the
  representation *is* the algorithm; carry the set as merged ranges and sum
  their lengths instead of materialising it.
- Ranges survive the same recurrence because nothing destroys interval-ness: a
  halfline cut trims one endpoint, a shift moves both, a reflection swaps them,
  and a union fuses runs whose end and start differ by one (`lo <= hi + 1` —
  `dedup`, one step further on). `Vec::dedup_by` writes that merge in place: its
  closure may mutate the retained element.
- `mem::swap` on two buffers is the ping-pong idiom: a `Vec` is a three-word
  handle, so the swap is O(1) and a following `clear()` keeps the allocation.
  `clone()` pays a full copy every iteration, and `take()` throws the capacity
  away.
- A diagnostic that stops at a cap and returns what it collected reads as a
  plausible answer. A measurement has to announce that it truncated, or the
  truncation becomes a false fact.

