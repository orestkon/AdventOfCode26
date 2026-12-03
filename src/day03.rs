//! Day 3: Foggy Forest.
//!
//! Part 1: Count the grid-aligned squares whose four corners are all trees.
//! Part 2: Same, but squares may be rotated by any angle.

/// Whether `(r, c)` holds a tree.
///
/// The coordinates are signed because a rotated square can ask about cells
/// left of or above the map. Every position outside the map is ground.
fn is_tree(rows: &[&[u8]], r: isize, c: isize) -> bool {
    let (Ok(r), Ok(c)) = (usize::try_from(r), usize::try_from(c)) else {
        return false;
    };
    rows.get(r).and_then(|row| row.get(c)) == Some(&b'#')
}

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

pub fn part2(input: &str) -> i64 {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut trees: Vec<(usize, usize)> = Vec::new();

    for (r, row) in rows.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r, c));
            }
        }
    }

    // Treat every pair of trees as one diagonal of a candidate square. A
    // square has two diagonals, so each square is found exactly twice and the
    // final count is halved.
    let mut diagonals: i64 = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            let (r1, c1) = (r1 as isize, c1 as isize);
            let (r2, c2) = (r2 as isize, c2 as isize);

            // Twice the midpoint of the diagonal, and the diagonal itself.
            let (sr, sc) = (r1 + r2, c1 + c2);
            let (dr, dc) = (r2 - r1, c2 - c1);

            // The other two corners land on whole cells only when the
            // diagonal joins two cells of the same checkerboard colour.
            if (dr + dc) % 2 != 0 {
                continue;
            }

            // Rotate the half-diagonal by a quarter turn to reach them.
            let (r3, c3) = ((sr - dc) / 2, (sc + dr) / 2);
            let (r4, c4) = ((sr + dc) / 2, (sc - dr) / 2);

            if is_tree(&rows, r3, c3) && is_tree(&rows, r4, c4) {
                diagonals += 1;
            }
        }
    }

    debug_assert_eq!(diagonals % 2, 0, "Every square has two diagonals");
    diagonals / 2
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
