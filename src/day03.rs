//! Day 3: Foggy Forest.
//!
//! Part 1: Count the grid-aligned squares whose four corners are all trees.
//! Part 2: TODO once part 1 is solved.

pub fn part1(input: &str) -> i64 {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut cols: Vec<usize> = Vec::with_capacity(32);

    let mut answer: i64 = 0;
    for (r, row) in rows.iter().enumerate() {
        cols.clear();
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                cols.push(c);
            }
        }

        for (i, &c1) in cols.iter().enumerate() {
            for &c2 in &cols[i + 1..] {
                let distance = c2 - c1;
                if let Some(bottom) = rows.get(r + distance)
                    && bottom[c1] == b'#'
                    && bottom[c2] == b'#'
                {
                    answer += 1;
                }
            }
        }
    }
    answer
}

pub fn part2(_input: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Maps from the puzzle statement, with the number of grid-aligned
    /// squares each one contains.
    const SAMPLES: &[(&str, i64)] = &[
        // One square: side 4.
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        // One square: side 3.
        (
            "\
.#..#
.....
.....
.#..#",
            1,
        ),
        // One square: side 1.
        (
            "\
.....
.....
.....
.##..
.##..",
            1,
        ),
        // One square: side 3.
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        // Two squares: side 3 and side 1.
        (
            "\
#..#
.##.
.##.
#..#",
            2,
        ),
        // Two squares: both side 4.
        (
            "\
#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        // Two squares: both side 4.
        (
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        // Two squares: both side 1.
        (
            "\
.##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        // Five squares: two side 2 pairs plus one side 4.
        (
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        // Thirty squares: 16 + 9 + 4 + 1.
        (
            "\
#####
#####
#####
#####
#####",
            30,
        ),
    ];

    #[test]
    fn part1_samples() {
        for &(input, expected) in SAMPLES {
            assert_eq!(part1(input), expected, "map:\n{input}");
        }
    }

    // TODO: add a part 2 sample test once the second half of the puzzle is
    // revealed.
}
