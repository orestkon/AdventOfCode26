//! Day 7: Lava Flows.
//!
//! Part 1: resolve the location constraints until the SHOVEL's coordinates
//! are known, then report them.
//! Part 2: the barrel is under the location named `X`. Propagation never
//! reaches it, but elimination over the same instructions determines it.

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

/// Anything smaller in magnitude than this counts as zero. Elimination in
/// `f64` leaves entries that should be zero at around 1e-16.
const EPSILON: f64 = 1e-9;

#[derive(Debug)]
struct System<'location> {
    column: HashMap<&'location str, usize>,
    rows: Vec<Vec<f64>>,
    pivots: Vec<usize>,
}

fn row_for<'location>(rule: &Rule<'location>, column: &HashMap<&'location str, usize>) -> Vec<f64> {
    let ncols = column.len();
    let mut row: Vec<f64> = vec![0.0; ncols + 2];

    match *rule {
        Rule::At { name, at } => {
            row[column[name]] += 1.0;
            row[ncols] = at.0 as f64;
            row[ncols + 1] = at.1 as f64;
        }
        Rule::Offset { name, delta, from } => {
            row[column[name]] += 1.0;
            row[column[from]] -= 1.0;
            row[ncols] = delta.0 as f64;
            row[ncols + 1] = delta.1 as f64;
        }
        Rule::Between { name, a, b } => {
            row[column[a]] += 1.0;
            row[column[b]] += 1.0;
            row[column[name]] -= 2.0;
        }
    }
    row
}

impl<'location> System<'location> {
    fn from_rules(rules: &[Rule<'location>]) -> Self {
        let mut names: Vec<&'location str> = Vec::new();
        for rule in rules {
            match *rule {
                Rule::At { name, .. } => names.push(name),
                Rule::Offset { name, from, .. } => {
                    names.push(name);
                    names.push(from);
                }
                Rule::Between { name, a, b } => {
                    names.push(name);
                    names.push(a);
                    names.push(b);
                }
            }
        }
        names.sort();
        names.dedup();

        let column: HashMap<&'location str, usize> = names
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, i))
            .collect();

        let rows: Vec<Vec<f64>> = rules.iter().map(|rule| row_for(rule, &column)).collect();

        let pivots: Vec<usize> = Vec::new();

        System {
            column,
            rows,
            pivots,
        }
    }

    /// Puts the matrix in reduced row echelon form. Each pivot column becomes a
    /// unit vector, so a determined variable reads straight off its row; the
    /// columns that get no pivot are the free ones.
    fn rref(&mut self) {
        let ncols = self.column.len();
        let rhs = ncols; // first of the two right-hand-side columns
        let mut pivot_row = 0;

        for col in 0..ncols {
            if pivot_row == self.rows.len() {
                break;
            }

            // Partial pivoting: the largest magnitude in the column is the
            // safest divisor, and if the largest is zero the column is free.
            let mut best = pivot_row;
            for r in pivot_row..self.rows.len() {
                if self.rows[r][col].abs() > self.rows[best][col].abs() {
                    best = r;
                }
            }
            if self.rows[best][col].abs() < EPSILON {
                continue;
            }
            self.rows.swap(pivot_row, best);

            let pivot = self.rows[pivot_row][col];
            for value in &mut self.rows[pivot_row] {
                *value /= pivot;
            }

            // Clearing every other row, not just the ones below, is what makes
            // this reduced rather than merely echelon: no back-substitution
            // is needed afterwards.
            let pivot_values = self.rows[pivot_row].clone();
            for r in 0..self.rows.len() {
                if r == pivot_row {
                    continue;
                }
                let factor = self.rows[r][col];
                if factor.abs() < EPSILON {
                    continue;
                }
                for (target, pivot_value) in self.rows[r].iter_mut().zip(&pivot_values) {
                    *target -= factor * pivot_value;
                }
            }

            self.pivots.push(col);
            pivot_row += 1;
        }

        // A row that never received a pivot holds no information, so a nonzero
        // right-hand side there means the instructions contradict each other.
        for row in &self.rows[pivot_row..] {
            let coefficients_are_zero = row[..rhs].iter().all(|value| value.abs() < EPSILON);
            let rhs_is_zero = row[rhs..].iter().all(|value| value.abs() < EPSILON);
            assert!(
                coefficients_are_zero && rhs_is_zero,
                "contradictory instructions: {row:?}"
            );
        }
    }

    /// The coordinate of `name` on `axis` (0 for x, 1 for y), or `None` when
    /// the instructions leave it free.
    ///
    /// A name is determined exactly when its pivot row has no weight on any
    /// free column: the free variables are what the value could otherwise
    /// slide with.
    fn value(&self, name: &str, axis: usize) -> Option<i64> {
        let ncols = self.column.len();
        let col = *self.column.get(name)?;
        // `pivots[i]` is the column isolated by row `i`, so its position in
        // the list is the row to read.
        let row = self.pivots.iter().position(|&pivot| pivot == col)?;

        let depends_on_a_free_variable =
            (0..ncols).any(|c| !self.pivots.contains(&c) && self.rows[row][c].abs() > EPSILON);
        if depends_on_a_free_variable {
            return None;
        }

        let raw = self.rows[row][ncols + axis];
        let rounded = raw.round();
        assert!(
            (raw - rounded).abs() < 1e-6,
            "{name} on axis {axis} resolved to {raw}, which is not an integer"
        );
        Some(rounded as i64)
    }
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

/// Solves part 1 with the linear solver instead of constraint propagation.
///
/// Kept next to `part1` as a second opinion: the two agree on the SHOVEL, and
/// the propagation path stays in the file as the puzzle's own derivation.
pub fn part1_alternative(input: &str) -> String {
    let mut system = System::from_rules(&parse(input));
    system.rref();
    let x = system.value("SHOVEL", 0).expect("SHOVEL is not determined");
    let y = system.value("SHOVEL", 1).expect("SHOVEL is not determined");
    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    let rules = parse(input);
    let mut system = System::from_rules(&rules);
    system.rref();
    let x = system
        .value("X", 0)
        .expect("X is not determined by these instructions");
    let y = system
        .value("X", 1)
        .expect("X is not determined by these instructions");
    format!("{x},{y}")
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

    const SAMPLE2: &str = "\
C is at 4,4
X is between A and C
A is between X and C";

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
    fn part1_alternative_agrees_with_propagation() {
        assert_eq!(part1_alternative(SAMPLE), "10185,13797");
        assert_eq!(part1_alternative(SAMPLE), part1(SAMPLE));
    }

    #[test]
    fn system_columns_cover_every_name() {
        let sys = System::from_rules(&parse(SAMPLE2));
        let mut names: Vec<&str> = sys.column.keys().copied().collect();
        names.sort();
        assert_eq!(names, ["A", "C", "X"]); // X is source-only: it must still get a column

        let sys = System::from_rules(&parse(SAMPLE));
        assert_eq!(sys.column.len(), 9); // H appears only as a source, in "G is +0,-0 from H"
        assert_eq!(sys.rows.len(), 8);
    }

    #[test]
    fn system_encodes_each_rule() {
        let sys = System::from_rules(&parse(SAMPLE2)); // columns: A=0, C=1, X=2, x_rhs=3, y_rhs=4
        assert_eq!(
            sys.rows,
            vec![
                vec![0., 1., 0., 4., 4.],  // C is at 4,4
                vec![1., 1., -2., 0., 0.], // X is between A and C
                vec![-2., 1., 1., 0., 0.], // A is between X and C
            ]
        );
    }

    #[test]
    fn rref_solves_two_equations() {
        let mut sys = System {
            column: HashMap::from([("x", 0), ("y", 1)]),
            rows: vec![
                vec![2., 1., 5., 0.],  // 2x + y = 5
                vec![1., -1., 1., 0.], //  x - y = 1
            ],
            pivots: Vec::new(),
        };
        sys.rref();
        assert_eq!(sys.pivots, [0, 1]);
        assert_eq!(sys.rows[0], [1., 0., 2., 0.]); // x = 2
        assert_eq!(sys.rows[1], [0., 1., 1., 0.]); // y = 1
    }

    #[test]
    fn rref_leaves_a_free_column() {
        let mut sys = System {
            column: HashMap::from([("x", 0), ("y", 1)]),
            rows: vec![vec![2., 1., 5., 0.]], // one equation, two unknowns
            pivots: Vec::new(),
        };
        sys.rref();
        assert_eq!(sys.pivots, [0]); // y (column 1) gets no pivot: it is free
        assert_eq!(sys.rows[0], [1., 0.5, 2.5, 0.]); // x = 2.5 - 0.5y
    }

    #[test]
    fn value_is_none_when_the_row_depends_on_a_free_column() {
        let mut sys = System {
            column: HashMap::from([("x", 0), ("y", 1)]),
            rows: vec![vec![2., 1., 5., 0.]],
            pivots: Vec::new(),
        };
        sys.rref();
        assert_eq!(sys.value("x", 0), None); // x = 2.5 - 0.5y: y is free
        assert_eq!(sys.value("y", 0), None); // y has no pivot at all
    }

    #[test]
    fn value_reads_a_determined_row() {
        let mut sys = System {
            column: HashMap::from([("x", 0), ("y", 1)]),
            rows: vec![vec![2., 1., 5., 0.], vec![1., -1., 1., 0.]],
            pivots: Vec::new(),
        };
        sys.rref();
        assert_eq!(sys.value("x", 0), Some(2));
        assert_eq!(sys.value("y", 0), Some(1));
        assert_eq!(sys.value("y", 1), Some(0)); // no y-axis constraints: 0
        assert_eq!(sys.value("z", 0), None); // not a location at all
    }

    #[test]
    fn value_solves_the_stalled_sample() {
        let mut sys = System::from_rules(&parse(SAMPLE2));
        sys.rref();
        assert_eq!(sys.value("X", 0), Some(4));
        assert_eq!(sys.value("X", 1), Some(4));
        assert_eq!(sys.value("A", 0), Some(4));
    }

    #[test]
    fn part2_sample() {
        assert!(!resolve(&parse(SAMPLE2)).contains_key("X"));
        assert_eq!(part2(SAMPLE2), "4,4");
    }
}
