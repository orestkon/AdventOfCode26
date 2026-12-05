//! Day 5: Rhythmic Factory.
//!
//! Part 1: Sum every distinct value reachable from a display of 0 in at most
//! three button presses.
//!
//! Part 2: Same sum, over any number of presses. The screen holds at most
//! four digits, so a press that would exceed 9999 leaves the display
//! unchanged; the reachable set is the closure of that press relation, which
//! is finite because the display cannot grow past the limit.

use std::collections::HashSet;

const VALUE_LIMIT: u64 = 9999;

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

fn press_button(button: Button, value: u64) -> u64 {
    let next = apply(button, value);
    if next > VALUE_LIMIT {
        return value;
    }
    next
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
                next.insert(press_button(button, value));
            }
        }
        reachable = next;
    }
    reachable.iter().sum::<u64>() as i64
}

pub fn part2(input: &str) -> i64 {
    let buttons = parse_buttons(input);
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut frontier: Vec<u64> = vec![0];

    while let Some(value) = frontier.pop() {
        for &button in &buttons {
            let next = press_button(button, value);
            if reachable.insert(next) {
                frontier.push(next);
            }
        }
    }
    reachable.iter().sum::<u64>() as i64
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

    /// The statement's first part 2 example: 4096 doubled still fits.
    #[test]
    fn press_multiplies_while_the_result_fits() {
        assert_eq!(press_button(Button::Mul(2), 4096), 8192);
    }

    /// The statement's second part 2 example: 8192 doubled would need five
    /// digits, so the display keeps 8192.
    #[test]
    fn press_beyond_the_screen_does_nothing() {
        assert_eq!(press_button(Button::Mul(2), 8192), 8192);
    }

    /// Appending a digit is allowed as long as the result still fits: 999 has
    /// three digits, 9995 has four.
    #[test]
    fn press_appends_a_fourth_digit() {
        assert_eq!(press_button(Button::Digit(5), 999), 9995);
    }

    /// The same append from 9999 would make five digits, so nothing happens.
    #[test]
    fn press_append_beyond_the_screen_does_nothing() {
        assert_eq!(press_button(Button::Digit(5), 9999), 9999);
    }

    /// `oct` can also grow the value — 9999 is 23437 in octal, five digits —
    /// so the limit applies to it too, not just to arithmetic.
    #[test]
    fn press_oct_beyond_the_screen_does_nothing() {
        assert_eq!(press_button(Button::Oct, 9999), 9999);
        assert_eq!(press_button(Button::Oct, 999), 1747);
    }

    /// Buttons that can never grow the value must be untouched by the limit.
    #[test]
    fn press_does_not_disturb_ordinary_values() {
        assert_eq!(press_button(Button::Replace('1', '8'), 101), 808);
        assert_eq!(press_button(Button::Bksp, 0), 0);
        assert_eq!(press_button(Button::Div(7), 118), 16);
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
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 35_332_647);
    }
}
