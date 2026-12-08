//! Day 8: Word Pass.
//!
//! Part 1: extend the seed by copying each step's reversed window onto the end
//! until the password range is covered, then read the password out of it.
//! Part 2: the start is shifted past any string that can be materialised, so
//! a position is resolved back through the mirrors until it lands in the seed
//! instead of extending the string.

/// Extends `seed` by the pass rule until it holds at least `limit` chars:
/// step N copies the `N` letters starting at its `N`th letter, reversed, onto
/// the end.
fn extend_string(seed: &str, limit: usize) -> String {
    let mut s = String::from(seed);
    let mut step = 1;

    while s.chars().count() < limit {
        let window: Vec<char> = s.chars().skip(step - 1).take(step).collect();
        s.extend(window.into_iter().rev());
        step += 1;
    }
    s
}

pub fn part1(input: &str) -> String {
    let mut fields = input
        .lines()
        .map(|line| line.split_once(':').expect("Label: value").1.trim());
    let seed = fields.next().expect("seed");
    let start: usize = fields.next().expect("start").parse().expect("number");
    let length: usize = fields.next().expect("length").parse().expect("number");

    let needed = start - 1 + length;
    let answer = extend_string(seed, needed);
    answer.chars().skip(start - 1).take(length).collect()
}

/// Length of the string after `k` steps: the seed plus the blocks appended by
/// steps `1..=k`, which sum to `k(k+1)/2`.
fn step_length(seed_length: usize, k: usize) -> usize {
    seed_length + k * (k + 1) / 2
}

/// The step whose appended block holds `position`: the smallest `k` with
/// `step_length(seed_length, k) > position`.
///
/// Doubling finds an upper bound, then bisection narrows it: the walk from
/// `k = 1` is the quadratic length itself, ~1.4 million steps for a part 2
/// position, while this is ~25 comparisons.
fn first_step_containing(seed_length: usize, position: usize) -> usize {
    let mut upper_bound = 1;
    while step_length(seed_length, upper_bound) <= position {
        upper_bound *= 2;
    }

    // Invariant: step_length(lo) <= position < step_length(hi).
    let mut lower_bound = upper_bound / 2;
    while upper_bound - lower_bound > 1 {
        let middle = lower_bound + (upper_bound - lower_bound) / 2;
        if step_length(seed_length, middle) <= position {
            lower_bound = middle;
        } else {
            upper_bound = middle;
        }
    }
    upper_bound
}

fn char_at(seed: &str, position: usize) -> char {
    let mut p = position;
    let seed_length = seed.chars().count();
    while p >= seed_length {
        let k = first_step_containing(seed_length, p);
        let j = p - step_length(seed_length, k - 1);
        p = 2 * k - 2 - j;
    }
    seed.chars().nth(p).expect("p is inside the seed")
}

pub fn part2(input: &str) -> String {
    let mut fields = input
        .lines()
        .map(|line| line.split_once(':').expect("Label: value").1.trim());
    let seed = fields.next().expect("seed");
    let start: usize = fields.next().expect("start").parse().expect("number");
    let length: usize = fields.next().expect("length").parse().expect("number");

    const SECURITY_PROTOCOL_OFFSET: usize = 100_000_000_000_000;

    let start = start + SECURITY_PROTOCOL_OFFSET;
    (0..length)
        .map(|i| char_at(seed, (start - 1) + i))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), "dceacbed");
    }

    #[test]
    fn part1_sample_with_trailing_newline() {
        assert_eq!(part1(&format!("{SAMPLE}\n")), "dceacbed");
    }

    #[test]
    fn extends_through_step_three() {
        // At `abcdeacb`, step 3 copies `cde` from position 3, reversed, onto
        // the end.
        assert_eq!(extend_string("abcde", 11), "abcdeacbedc");
    }

    #[test]
    fn extends_to_the_diagrams_last_step() {
        // The string is 71 chars long right after the last step shown (11).
        assert_eq!(
            extend_string("abcde", 71),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    fn char_at_agrees_with_simulation() {
        let simulated = extend_string("abcde", 71);
        for (position, expected) in simulated.chars().enumerate() {
            assert_eq!(char_at("abcde", position), expected, "position {position}");
        }
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), "edebcaac");
    }
}
