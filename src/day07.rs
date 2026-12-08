//! Day 7: Lava Flows.
//!
//! Part 1: resolve the location constraints until the SHOVEL's coordinates
//! are known, then report them.
//! Part 2:

use std::collections::HashMap;

type Coordinates = (i64, i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule<'location> {
    At {
        name: &'location str,
        at: Coordinates,
    },
    Offset {
        name: &'location str,
        delta: Coordinates,
        from: &'location str,
    },
    Between {
        name: &'location str,
        a: &'location str,
        b: &'location str,
    },
}

fn parse_point(text: &str) -> Coordinates {
    let (x, y) = text
        .split_once(',')
        .unwrap_or_else(|| panic!("{text:?} is not a coordinate pair"));
    (
        x.parse()
            .unwrap_or_else(|err| panic!("{x:?} is not a number: {err}")),
        y.parse()
            .unwrap_or_else(|err| panic!("{y:?} is not a number: {err}")),
    )
}

fn parse_line(line: &str) -> Rule<'_> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        [name, "is", "at", point] => Rule::At {
            name,
            at: parse_point(point),
        },
        [name, "is", delta, "from", from] => Rule::Offset {
            name,
            delta: parse_point(delta),
            from,
        },
        [name, "is", "between", a, "and", b] => Rule::Between { name, a, b },
        other => panic!("unknown instruction: {other:?}"),
    }
}

fn parse<'location>(input: &'location str) -> Vec<Rule<'location>> {
    input.lines().map(parse_line).collect()
}

fn apply<'location>(
    rule: &Rule<'location>,
    known: &HashMap<&'location str, Coordinates>,
) -> Option<(&'location str, Coordinates)> {
    let candidate = match *rule {
        Rule::At { name, at } => Some((name, at)),
        Rule::Offset { name, delta, from } => known
            .get(from)
            .map(|point| (name, (point.0 + delta.0, point.1 + delta.1)))
            .or_else(|| {
                known
                    .get(name)
                    .map(|point| (from, (point.0 - delta.0, point.1 - delta.1)))
            }),
        Rule::Between { name, a, b } => known
            .get(a)
            .zip(known.get(b))
            .map(|(a, b)| (name, midpoint(*a, *b)))
            .or_else(|| {
                known
                    .get(name)
                    .zip(known.get(a))
                    .map(|(middle, a)| (b, reflect(*middle, *a)))
            })
            .or_else(|| {
                known
                    .get(name)
                    .zip(known.get(b))
                    .map(|(middle, b)| (a, reflect(*middle, *b)))
            }),
    };

    let (name, coordinates) = candidate?;
    match known.get(name) {
        Some(&existing) if existing == coordinates => None,
        Some(&existing) => {
            panic!("contradictory instructions for {name}: {existing:?} vs {coordinates:?}")
        }
        None => Some((name, coordinates)),
    }
}

fn midpoint(a: Coordinates, b: Coordinates) -> Coordinates {
    let (x, y) = (a.0 + b.0, a.1 + b.1);
    assert!(
        x % 2 == 0 && y % 2 == 0,
        "midpoint of {a:?} and {b:?} is not an integer point; \
         this input assumes midpoints land on lattice points"
    );
    (x / 2, y / 2)
}

fn reflect(middle: Coordinates, end: Coordinates) -> Coordinates {
    (2 * middle.0 - end.0, 2 * middle.1 - end.1)
}

/// Propagates every rule to a fixpoint: a pass applies each rule once and the
/// loop stops when a pass adds nothing. Rules whose inputs stay unknown are
/// inert, not errors: the input carries instructions for unrelated locations.
fn resolve<'location>(rules: &[Rule<'location>]) -> HashMap<&'location str, Coordinates> {
    let mut known: HashMap<&'location str, Coordinates> = HashMap::new();
    loop {
        let mut progress = false;
        for rule in rules {
            if let Some((name, coordinates)) = apply(rule, &known) {
                known.insert(name, coordinates);
                progress = true;
            }
        }
        if !progress {
            return known;
        }
    }
}

pub fn part1(input: &str) -> String {
    let rules = parse(input);
    let known = resolve(&rules);
    let (x, y) = known.get("SHOVEL").expect("SHOVEL unresolved");
    format!("{x},{y}")
}

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn all_rules_parsed() {
        assert_eq!(parse(SAMPLE).len(), SAMPLE.lines().count())
    }

    #[test]
    fn parse_sample() {
        let expected = vec![
            Rule::At {
                name: "A",
                at: (10_606, 13_707),
            },
            Rule::Offset {
                name: "B",
                delta: (17, -161),
                from: "A",
            },
            Rule::Offset {
                name: "C",
                delta: (-91, 60),
                from: "D",
            },
            Rule::At {
                name: "E",
                at: (10_379, 13_888),
            },
            Rule::Offset {
                name: "G",
                delta: (0, 0),
                from: "H",
            },
            Rule::Between {
                name: "SHOVEL",
                a: "F",
                b: "C",
            },
            Rule::At {
                name: "F",
                at: (9_960, 13_817),
            },
            Rule::Between {
                name: "D",
                a: "E",
                b: "B",
            },
        ];
        assert_eq!(parse(SAMPLE), expected);
    }

    #[test]
    fn offset_derives_source_from_destination() {
        let rule = Rule::Offset {
            name: "B",
            delta: (1, 2),
            from: "A",
        };
        let known = HashMap::from([("B", (11, 12))]);
        assert_eq!(apply(&rule, &known), Some(("A", (10, 10))));
    }

    #[test]
    fn between_derives_endpoint_from_midpoint() {
        let rule = Rule::Between {
            name: "M",
            a: "A",
            b: "B",
        };
        let known = HashMap::from([("M", (5, 5)), ("A", (1, 1))]);
        assert_eq!(apply(&rule, &known), Some(("B", (9, 9))));
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), "10185,13797");
    }

    #[test]
    #[ignore = "Part 2 is unknown"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
