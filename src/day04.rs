//! Day 4: Perilous Pier.
//!
//! Part 1: Sum, over every damaged barcode, the length of the shortest
//! instruction list the printer can repeat to reproduce it. Each `?` may be
//! printed as any of the six colors.

/// Whether one instruction list of length `p` can reproduce `barcode`.
///
/// The printer emits the same instruction at every position in a residue
/// class modulo `p`, so two known colors in the same class must agree.
fn repeatable(barcode: &[u8], p: usize) -> bool {
    let mut slots: Vec<Option<u8>> = vec![None; p];
    for (i, &c) in barcode.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        match slots[i % p] {
            None => slots[i % p] = Some(c),
            Some(seen) if seen == c => {}
            Some(_) => return false,
        }
    }
    true
}

/// The shortest instruction list for one barcode.
///
/// `barcode.len()` always works, because then every position sits in its own
/// residue class;
fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&p| repeatable(barcode, p))
        .expect("p = barcode.len() always works")
}

pub fn part1(input: &str) -> i64 {
    let answer: usize = input.lines().map(str::as_bytes).map(min_instructions).sum();
    answer as i64
}

pub fn part2(input: &str) -> i64 {
    let barcode: String = input.lines().collect();
    min_instructions(barcode.as_bytes()) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The damaged barcodes from the statement, in order.
    const SAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    /// Each sample barcode beside the fewest instructions it needs. Summed,
    /// these are the statement's 16.
    const SAMPLE_COSTS: &[(&str, i64)] = &[
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 16);
    }

    /// Each barcode alone, so a failure names the one with the wrong cost.
    /// This is also the test that catches the `p` must divide `n` trap:
    /// `?rv` has length 3 and answer 2.
    #[test]
    fn part1_costs_each_sample_barcode() {
        for &(barcode, expected) in SAMPLE_COSTS {
            assert_eq!(part1(barcode), expected, "barcode: {barcode}");
        }
    }

    /// The part 2 example: one barcode split across fourteen lines. Joined,
    /// it matches the statement's `rro???g?g?...r??v?r`, which needs 16
    /// instructions such as `rrovbrgogryybvro`.
    const PART2_SAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_sample() {
        assert_eq!(part2(PART2_SAMPLE), 16);
    }

    /// A document without stray newlines is just one barcode, so part 2 must
    /// agree with the per-barcode costs part 1 is already tested against.
    #[test]
    fn part2_of_one_line_is_part1() {
        for &(barcode, expected) in SAMPLE_COSTS {
            assert_eq!(part2(barcode), expected, "barcode: {barcode}");
        }
    }
}
