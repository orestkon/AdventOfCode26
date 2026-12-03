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

    /// Maps from the part 1 statement, with the number of grid-aligned
    /// squares each one contains.
    const PART1_SAMPLES: &[(&str, i64)] = &[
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

    /// Maps from the part 2 statement, with the number of squares at any
    /// rotation each one contains.
    const PART2_SAMPLES: &[(&str, i64)] = &[
        // One square: axis-aligned, side 4.
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        // One square: rotated.
        (
            "\
.#...
....#
.....
#....
...#.",
            1,
        ),
        // One square: rotated 45 degrees.
        (
            "\
..#..
.....
#...#
.....
..#..",
            1,
        ),
        // One square: rotated.
        (
            "\
....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        // Six squares: four axis-aligned, one rotated, one large.
        (
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        // Six squares, none of them axis-aligned.
        (
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        // Five squares: the same map scores 1 in part 1.
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        // 196 squares: 91 axis-aligned plus 105 rotated.
        (
            "\
#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];

    #[test]
    fn part1_samples() {
        for &(input, expected) in PART1_SAMPLES {
            assert_eq!(part1(input), expected, "map:\n{input}");
        }
    }

    #[test]
    fn part2_samples() {
        for &(input, expected) in PART2_SAMPLES {
            assert_eq!(part2(input), expected, "map:\n{input}");
        }
    }

    /// A rotated square is still a square, so part 2 can never count fewer
    /// than part 1.
    #[test]
    fn part2_covers_part1() {
        for &(input, _) in PART1_SAMPLES {
            assert!(
                part2(input) >= part1(input),
                "part 2 must include the axis-aligned squares, map:\n{input}"
            );
        }
    }
}
