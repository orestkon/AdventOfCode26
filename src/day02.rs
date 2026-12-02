//! Day 2: Fulminating Farmland.
//!
//! Part 1: Subtraction in a Ring.
//! Part 2: Sort & restructure the input. Then reuse part1.

fn value(c: char) -> Option<u8> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn to_digits(line: &str) -> Option<Vec<u8>> {
    line.chars().map(value).collect()
}

fn solve(digits: &[u8]) -> i64 {
    let mut distance: i64 = 0;
    let mut prev: i64 = 0;
    for &d in digits {
        let d = i64::from(d);
        let step = (d - prev).rem_euclid(6);
        distance += if step == 0 { 6 } else { step };
        prev = d;
    }
    distance
}

pub fn part1(input: &str) -> i64 {
    let Some(digits) = to_digits(input.trim()) else {
        panic!("Input contains a character outside r o y g b v");
    };
    solve(&digits)
}

pub fn part2(input: &str) -> i64 {
    let Some(mut digits) = to_digits(input.trim()) else {
        panic!("Input contains a character outside r o y g b v");
    };
    digits.sort_unstable_by(|a, b| b.cmp(a));
    let red = digits.iter().filter(|&&d| d == 0).count();
    digits.rotate_right(red);

    solve(&digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_0: &str = "obbvb";
    const SAMPLE_1: &str = "roygbv";
    const SAMPLE_2: &str = "vbgyor";
    const SAMPLE_3: &str = "vvvvvv";

    const SAMPLE_4: &str = "rybryb";
    const SAMPLE_5: &str = "vrvbvg";
    const SAMPLE_6: &str = "groovyyoyo";
    const SAMPLE_7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE_0), 16);
        assert_eq!(part1(SAMPLE_1), 11);
        assert_eq!(part1(SAMPLE_2), 30);
        assert_eq!(part1(SAMPLE_3), 35);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE_4), 32);
        assert_eq!(part2(SAMPLE_5), 33);
        assert_eq!(part2(SAMPLE_6), 55);
        assert_eq!(part2(SAMPLE_7), 103);
    }
}
