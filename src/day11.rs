//! Day 11: Sprawling Warehouse.
//!
//! Part 1: run the program from item number 2026 and report the location ID.
//! Part 2: count the location IDs that produce item number 2026, by inverting
//!         the program backwards over ranges of accumulator values.

#[derive(Clone, Copy)]
enum Condition {
    Less(i64),
    Greater(i64),
}

impl Condition {
    fn apply(self, acc: i64) -> bool {
        match self {
            Condition::Less(y) => acc < y,
            Condition::Greater(y) => acc > y,
        }
    }
}

#[derive(Clone, Copy)]
enum Instruction {
    Add(i64),
    SubFrom(i64),
}

impl Instruction {
    fn execute(self, before: i64) -> i64 {
        match self {
            Instruction::Add(x) => before + x,
            Instruction::SubFrom(x) => x - before,
        }
    }

    fn inverse(self, after: i64) -> i64 {
        match self {
            Instruction::Add(x) => after - x,
            Instruction::SubFrom(x) => x - after,
        }
    }
}

#[derive(Clone, Copy)]
struct Operation {
    instruction: Instruction,
    condition: Option<Condition>,
}

fn parse_number(token: &str) -> i64 {
    token
        .parse()
        .unwrap_or_else(|error| panic!("Expected a number, got {token:?}: {error}"))
}

fn parse_instruction(head: &[&str]) -> Instruction {
    match head {
        ["acc", "=", "acc", "+", x] => Instruction::Add(parse_number(x)),
        ["acc", "=", x, "-", "acc"] => Instruction::SubFrom(parse_number(x)),
        _ => panic!("Not an instruction: {head:?}"),
    }
}

fn parse_condition(tail: &[&str]) -> Condition {
    match tail {
        ["if", "acc", "<", y] => Condition::Less(parse_number(y)),
        ["if", "acc", ">", y] => Condition::Greater(parse_number(y)),
        _ => panic!("Not a condition: {tail:?}"),
    }
}

fn parse_line(line: &str) -> Operation {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let (head, tail) = tokens.split_at(5);

    let instruction: Instruction = parse_instruction(head);

    let condition: Option<Condition> = if tail.is_empty() {
        None
    } else {
        Some(parse_condition(tail))
    };

    Operation {
        instruction,
        condition,
    }
}

pub fn part1(input: &str) -> i64 {
    const INITIAL_VALUE: i64 = 2026;
    input
        .trim()
        .lines()
        .map(parse_line)
        .fold(INITIAL_VALUE, |acc, operation| {
            if operation
                .condition
                .is_none_or(|condition| condition.apply(acc))
            {
                operation.instruction.execute(acc)
            } else {
                acc
            }
        })
}

/// An inclusive interval of location IDs: every integer from `lo` to `hi`.
type Range = (i64, i64);

/// Location IDs that make the program report `target`, as ascending, merged
/// ranges. The number of IDs is unbounded in general, so the pre-states are
/// carried as intervals instead of individual integers.
fn locations(program: &[Operation], target: i64) -> Vec<Range> {
    let mut level: Vec<Range> = vec![(target, target)];
    let mut next: Vec<Range> = Vec::new();

    for operation in program.iter().rev() {
        next.clear();

        for &range in &level {
            match operation.condition {
                // No gate: the instruction always ran, so the pre-state is the
                // after-state mapped back through the inverse.
                None => next.push(inverse_range(operation.instruction, range)),
                Some(condition) => {
                    // The instruction did not run: the gate must reject the
                    // after-state, and the pre-state is the after-state.
                    next.extend(failing(condition, range));
                    // The instruction ran: the gate is evaluated on the
                    // before-state, so it is checked after mapping.
                    next.extend(passing(
                        condition,
                        inverse_range(operation.instruction, range),
                    ));
                }
            }
        }

        next.sort_unstable();
        next.dedup_by(|next, kept| {
            // Fuse ranges that share a boundary or overlap: no integer is
            // missing between them.
            let touching = next.0 <= kept.1.saturating_add(1);
            if touching {
                kept.1 = kept.1.max(next.1);
            }
            touching
        });

        std::mem::swap(&mut level, &mut next);
    }

    level
}

/// Map a whole range back through the instruction's inverse. The inverse is
/// monotone, so mapping the endpoints is enough; a reflection swaps them.
fn inverse_range(instruction: Instruction, (low, hi): Range) -> Range {
    let (a, b) = (instruction.inverse(low), instruction.inverse(hi));
    (a.min(b), a.max(b))
}

/// The part of `range` on which the gate rejects the value, if any.
fn failing(condition: Condition, (low, hi): Range) -> Option<Range> {
    match condition {
        Condition::Less(y) => (hi >= y).then_some((low.max(y), hi)),
        Condition::Greater(y) => (low <= y).then_some((low, hi.min(y))),
    }
}

/// The part of `range` on which the gate accepts the value, if any.
fn passing(condition: Condition, (low, hi): Range) -> Option<Range> {
    match condition {
        Condition::Less(y) => (low < y).then_some((low, hi.min(y.saturating_sub(1)))),
        Condition::Greater(y) => (hi > y).then_some((low.max(y.saturating_add(1)), hi)),
    }
}

pub fn part2(input: &str) -> usize {
    let program: Vec<Operation> = input.trim().lines().map(parse_line).collect();
    const TARGET: i64 = 2026;
    locations(&program, TARGET)
        .iter()
        .map(|&(low, hi)| (hi - low + 1) as usize)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    const LOCATIONS: &[i64] = &[
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 3545);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 40);
    }

    #[test]
    fn part2_locations() {
        let program: Vec<Operation> = SAMPLE.trim().lines().map(parse_line).collect();
        let found: Vec<i64> = locations(&program, 2026)
            .into_iter()
            .flat_map(|(lo, hi)| lo..=hi)
            .collect();
        assert_eq!(found, LOCATIONS);
    }

    #[test]
    fn inverse_undoes_execute() {
        for x in [-7, 0, 3, 51_499_346_273_588] {
            for instruction in [Instruction::Add(x), Instruction::SubFrom(x)] {
                for acc in [-9999, 0, 2026] {
                    assert_eq!(instruction.inverse(instruction.execute(acc)), acc);
                }
            }
        }
    }
}
