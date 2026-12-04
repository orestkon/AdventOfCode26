//! Day 4: Perilous Pier.
//!
//! Part 1: Sum, over every damaged barcode, the length of the shortest
//! instruction list the printer can repeat to reproduce it. Each `?` may be
//! printed as any of the six colors.

pub fn part1(input: &str) -> i64 {
    let mut answer: usize = 0;

    for barcode in input.lines().map(str::as_bytes) {
        for p in 1..=barcode.len() {
            let mut impossible = false;
            let mut slots: Vec<Option<u8>> = vec![None; p];
            for (i, &c) in barcode.iter().enumerate() {
                if c == b'?' {
                    continue;
                }
                match slots[i % p] {
                    None => slots[i % p] = Some(c),
                    Some(seen) if seen == c => {}
                    Some(_) => {
                        impossible = true;
                        break;
                    }
                }
            }
            if !impossible {
                answer += p;
                break;
            }
        }
    }
    answer as i64
}

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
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

    #[test]
    #[ignore = "part 2 is not known yet"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
