//! Day 12: Unfathomable Workshop.
//!
//! Part 1:
//! Part 2:

pub fn part1(_input: &str) -> i64 {
    unimplemented!("Part 1 is not implemented yet!")
}

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Room \"Ti\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 19472200);
    }

    #[test]
    #[ignore = "Part 2 is not known yet!"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
