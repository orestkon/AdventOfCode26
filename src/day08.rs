//! Day 8: Word Pass.
//!
//! Part 1: extend the seed by copying each step's reversed window onto the end
//! until the password range is covered, then read the password out of it.
//! Part 2:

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

pub fn part2(_input: &str) -> String {
    unimplemented!("")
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
    #[ignore = "Part 2 is not known yet!"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), "");
    }
}
