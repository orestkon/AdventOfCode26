//! Day 5: Rhythmic Factory.
//!
//! Part 1:
//! Part 2:

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Digit(u8),
    Mul(u64),
    Div(u64),
    Replace(char, char),
    Oct,
    Bksp,
}

fn apply(button: Button, value: u64) -> u64 {
    match button {
        Button::Digit(d) => value * 10 + u64::from(d),
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(from, to) => value
            .to_string()
            .replace(from, &to.to_string())
            .parse()
            .expect("Replacing one digit with another keeps a decimal string"),
        Button::Oct => format!("{:o}", value)
            .parse()
            .expect("Octal output is made of decimal digits"),
        Button::Bksp => value / 10,
    }
}

fn parse_button(token: &str) -> Button {
    if let Some(digit) = token.strip_prefix('*') {
        return Button::Mul(digit.parse().expect("This value should be a number"));
    }
    if let Some(digit) = token.strip_prefix('/') {
        return Button::Div(digit.parse().expect("This value should be a number"));
    }
    if let Some((a, b)) = token.split_once("->") {
        return Button::Replace(
            a.parse().expect("This should be a digit"),
            b.parse().expect("This should be a digit"),
        );
    }
    match token {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ => Button::Digit(token.parse().expect("This is a digit")),
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|b| b.trim_start_matches('[').trim_end_matches(']'))
        .map(parse_button)
        .collect()
}

pub fn part1(input: &str) -> i64 {
    let depth = 3;
    let buttons = parse_buttons(input);
    let mut reachable: HashSet<u64> = HashSet::from([0]);

    for _ in 0..depth {
        let mut next = reachable.clone();
        for &value in &reachable {
            for &button in &buttons {
                next.insert(apply(button, value));
            }
        }
        reachable = next;
    }
    reachable.iter().sum::<u64>() as i64
}

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    /// Appending on a screen showing 0 replaces it, which falls out of
    /// `0 * 10 + d` with no special case.
    #[test]
    fn digit_appends() {
        let digit = Button::Digit(3);
        assert_eq!(apply(digit, 0), 3);
        assert_eq!(apply(digit, apply(digit, 0)), 33);
    }

    #[test]
    fn mul_scales_the_value() {
        assert_eq!(apply(Button::Mul(11), 123), 1353);
    }

    /// 0 is a fixed point of multiplication, so `[*A]` on a fresh screen is a
    /// no-op rather than an error.
    #[test]
    fn mul_by_zero_stays_zero() {
        assert_eq!(apply(Button::Mul(11), 0), 0);
    }

    #[test]
    fn div_rounds_down() {
        let div = Button::Div(7);
        assert_eq!(apply(div, 118), 16);
        assert_eq!(apply(div, 16), 2);
    }

    /// Every occurrence, not just the first: `1` appears twice in 101.
    #[test]
    fn replace_substitutes_every_occurrence() {
        assert_eq!(apply(Button::Replace('1', '8'), 101), 808);
    }

    /// The screen shows a lone 0 as the digit zero, so `[0->8]` has a match.
    #[test]
    fn replace_matches_a_lone_zero() {
        assert_eq!(apply(Button::Replace('0', '8'), 0), 8);
    }

    /// A digit that never occurs leaves the value alone. This is the test an
    /// implementation that rebuilds the number from parts would fail.
    #[test]
    fn replace_is_identity_for_an_absent_digit() {
        assert_eq!(apply(Button::Replace('5', '1'), 123), 123);
    }

    #[test]
    fn oct_reformats_to_octal_digits() {
        let oct = Button::Oct;
        assert_eq!(apply(oct, 123), 173);
        assert_eq!(apply(oct, 173), 255);
    }

    /// 8 decimal is `10` in octal — the first value whose octal form has more
    /// digits than its decimal form.
    #[test]
    fn oct_of_a_single_digit() {
        assert_eq!(apply(Button::Oct, 8), 10);
    }

    /// Truncating the last digit and dividing by ten agree everywhere,
    /// including the single-digit case, which must land on 0 and stay there.
    #[test]
    fn bksp_drops_the_rightmost_digit() {
        let bksp = Button::Bksp;
        assert_eq!(apply(bksp, 26), 2);
        assert_eq!(apply(bksp, 2), 0);
        assert_eq!(apply(bksp, 0), 0);
    }

    /// Every button shape in the statement's sample, in ladder order. A rung
    /// that fires too early shows up here as a shifted variant.
    #[test]
    fn parses_every_button_shape() {
        assert_eq!(
            parse_buttons(SAMPLE),
            vec![
                Button::Digit(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace('1', '9'),
                Button::Oct,
                Button::Bksp,
            ]
        );
    }

    /// `*` and `/` carry whole numbers, not just digits, and the token stream
    /// is split on any whitespace — the real input file ends with a newline.
    #[test]
    fn parses_numbers_and_ignores_surrounding_whitespace() {
        assert_eq!(
            parse_buttons("[*11]\n[/7]  [1->8]\n"),
            vec![Button::Mul(11), Button::Div(7), Button::Replace('1', '8')]
        );
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 4268);
    }

    #[test]
    #[ignore = "part 2 is not known yet"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
