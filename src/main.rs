use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use aoc2026::{day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12};

const USAGE: &str = "\
Usage: cargo run -- <day> [options]

Arguments:
  <day>            puzzle day, 1-25

Options:
  --part <1|2>     run only one part (default: both)
  --input <path>   input file to read (default: inputs/dayNN.txt)
  -h, --help       show this help
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = match parse_args(env::args().skip(1))? {
        Cli::Help => {
            print!("{USAGE}");
            return Ok(());
        }
        Cli::Run(args) => args,
    };

    let input_path = args
        .input
        .unwrap_or_else(|| format!("inputs/day{:02}.txt", args.day));
    let input = fs::read_to_string(&input_path)
        .map_err(|err| format!("could not read {input_path}: {err}"))?;

    let parts: &[Part] = match args.part {
        Some(Part::One) => &[Part::One],
        Some(Part::Two) => &[Part::Two],
        None => &[Part::One, Part::Two],
    };

    for &part in parts {
        let started = Instant::now();
        let answer = solve(args.day, part, &input)?;
        println!(
            "Day {:02} · part {}: {answer} ({:.3?})",
            args.day,
            part.number(),
            started.elapsed()
        );
    }

    Ok(())
}

/// Dispatch to the requested day's solution.
///
/// Add a day by creating `src/dayNN.rs`, registering `pub mod dayNN;` in
/// `src/lib.rs`, and adding its `(N, Part::One)` / `(N, Part::Two)` arms here.
fn solve(day: u32, part: Part, input: &str) -> Result<String, String> {
    match (day, part) {
        (1, Part::One) => Ok(day01::part1(input).to_string()),
        (1, Part::Two) => Ok(day01::part2(input).to_string()),
        (2, Part::One) => Ok(day02::part1(input).to_string()),
        (2, Part::Two) => Ok(day02::part2(input).to_string()),
        (3, Part::One) => Ok(day03::part1(input).to_string()),
        (3, Part::Two) => Ok(day03::part2(input).to_string()),
        (4, Part::One) => Ok(day04::part1(input).to_string()),
        (4, Part::Two) => Ok(day04::part2(input).to_string()),
        (5, Part::One) => Ok(day05::part1(input).to_string()),
        (5, Part::Two) => Ok(day05::part2(input).to_string()),
        (6, Part::One) => Ok(day06::part1(input).to_string()),
        (6, Part::Two) => Ok(day06::part2(input).to_string()),
        (7, Part::One) => Ok(day07::part1(input).to_string()),
        (7, Part::Two) => Ok(day07::part2(input).to_string()),
        (8, Part::One) => Ok(day08::part1(input).to_string()),
        (8, Part::Two) => Ok(day08::part2(input).to_string()),
        (9, Part::One) => Ok(day09::part1(input).to_string()),
        (9, Part::Two) => Ok(day09::part2(input).to_string()),
        (10, Part::One) => Ok(day10::part1(input).to_string()),
        (10, Part::Two) => Ok(day10::part2(input).to_string()),
        (11, Part::One) => Ok(day11::part1(input).to_string()),
        (11, Part::Two) => Ok(day11::part2(input).to_string()),
        (12, Part::One) => Ok(day12::part1(input).to_string()),
        (12, Part::Two) => Ok(day12::part2(input).to_string()),
        _ => Err(format!(
            "day {day} part {} is not implemented yet",
            part.number()
        )),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    One,
    Two,
}

impl Part {
    fn number(self) -> u8 {
        match self {
            Part::One => 1,
            Part::Two => 2,
        }
    }
}

struct Args {
    day: u32,
    part: Option<Part>,
    input: Option<String>,
}

enum Cli {
    Run(Args),
    Help,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Cli, String> {
    let mut day = None;
    let mut part = None;
    let mut input = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Cli::Help),
            "--part" => {
                let value = args.next().ok_or("--part needs a value: 1 or 2")?;
                part = Some(match value.as_str() {
                    "1" => Part::One,
                    "2" => Part::Two,
                    other => return Err(format!("invalid part {other:?}: expected 1 or 2")),
                });
            }
            "--input" => {
                input = Some(args.next().ok_or("--input needs a file path")?);
            }
            option if option.starts_with('-') => {
                return Err(format!("unknown option {option:?}\n\n{USAGE}"));
            }
            value => {
                if day.is_some() {
                    return Err(format!(
                        "unexpected argument {value:?}: day is already set\n\n{USAGE}"
                    ));
                }
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| format!("invalid day {value:?}: expected 1-25"))?;
                if !(1..=25).contains(&parsed) {
                    return Err(format!("day must be between 1 and 25, got {parsed}"));
                }
                day = Some(parsed);
            }
        }
    }

    let day = day.ok_or_else(|| format!("missing day\n\n{USAGE}"))?;
    Ok(Cli::Run(Args { day, part, input }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, String> {
        parse_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn parses_day_with_defaults() {
        let Cli::Run(args) = parse(&["1"]).unwrap() else {
            panic!("expected a run command");
        };
        assert_eq!(args.day, 1);
        assert_eq!(args.part, None);
        assert_eq!(args.input, None);
    }

    #[test]
    fn parses_part_and_input() {
        let Cli::Run(args) = parse(&["12", "--part", "2", "--input", "ex.txt"]).unwrap() else {
            panic!("expected a run command");
        };
        assert_eq!(args.day, 12);
        assert_eq!(args.part, Some(Part::Two));
        assert_eq!(args.input.as_deref(), Some("ex.txt"));
    }

    #[test]
    fn help_is_a_command() {
        assert!(matches!(parse(&["--help"]), Ok(Cli::Help)));
    }

    #[test]
    fn rejects_out_of_range_day() {
        assert!(parse(&["0"]).is_err());
        assert!(parse(&["26"]).is_err());
    }

    #[test]
    fn rejects_unknown_option() {
        assert!(parse(&["1", "--wat"]).is_err());
    }
}
