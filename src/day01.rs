//! Day 1: Dusty Shed.
//!
//! Part 1: multiply the three most common IDs.
//! Part 2: multiply the three least common IDs.

use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part1(input: &str) -> i64 {
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        let id: i64 = line.parse().expect("an ID");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, usize)> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| Reverse(count));

    let answer: i64 = entries.iter().take(3).map(|&(id, _)| id).product();
    answer
}

pub fn part2(input: &str) -> i64 {
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        let id: i64 = line.parse().expect("an ID");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, usize)> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| count);

    let answer: i64 = entries.iter().take(3).map(|&(id, _)| id).product();
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 186_276);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 193_050);
    }
}
