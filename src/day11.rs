//! Day 11: Sprawling Warehouse.
//!
//! Part 1: run the program from item number 2026 and report the location ID.
//! Part 2:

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

enum Instruction {
    Add(i64),
    SubFrom(i64),
}

impl Instruction {
    fn execute(self, acc: i64) -> i64 {
        match self {
            Instruction::Add(x) => acc + x,
            Instruction::SubFrom(x) => x - acc,
        }
    }
}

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

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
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

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 3545);
    }

    #[test]
    #[ignore = "Part 2 is not known yet!"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
