//! Day 9: Peaceful Parlor.
//!
//! Part 1: deduce every damaged trace whose two connections are forced, then
//! sum each intact or deduced trace's base print time times its position
//! factor `1 + row + 1000 * col`.
//! Part 2: not solved yet - see `docs/backlog.md`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Left,
        Direction::Up,
        Direction::Right,
        Direction::Down,
    ];

    fn index(self) -> usize {
        match self {
            Direction::Left => 0,
            Direction::Up => 1,
            Direction::Right => 2,
            Direction::Down => 3,
        }
    }

    fn delta(self) -> (isize, isize) {
        match self {
            Direction::Left => (0, -1),
            Direction::Up => (-1, 0),
            Direction::Right => (0, 1),
            Direction::Down => (1, 0),
        }
    }

    fn opposite(self) -> Direction {
        Direction::ALL[(self.index() + 2) % 4]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply {
    Blocked,
    Optional,
    Forced,
}

impl Reply {
    /// Whether this reply is compatible with a shape that does or does not use
    /// the direction it was read from.
    fn allows(self, used: bool) -> bool {
        match (self, used) {
            (Reply::Blocked, true) => false, // a blocked direction cannot be used
            (Reply::Forced, false) => false, // a forced direction must be used
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Trace(Shape),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
}

impl Shape {
    const ALL: [Shape; 6] = [
        Shape::Vertical,
        Shape::Horizontal,
        Shape::F,
        Shape::Seven,
        Shape::L,
        Shape::J,
    ];

    fn ends(self) -> [Direction; 2] {
        match self {
            Shape::Vertical => [Direction::Up, Direction::Down],
            Shape::Horizontal => [Direction::Left, Direction::Right],
            Shape::F => [Direction::Right, Direction::Down],
            Shape::Seven => [Direction::Left, Direction::Down],
            Shape::L => [Direction::Up, Direction::Right],
            Shape::J => [Direction::Up, Direction::Left],
        }
    }
    fn has(self, direction: Direction) -> bool {
        self.ends().contains(&direction)
    }
    fn base_cost(self) -> i64 {
        match self {
            Shape::Vertical => 2,
            Shape::Horizontal => 3,
            Shape::F => 5,
            Shape::Seven => 7,
            Shape::L => 11,
            Shape::J => 13,
        }
    }
}

fn parse_tile(c: char) -> Tile {
    match c {
        '#' => Tile::Obstruction,
        '.' => Tile::Damaged,
        '|' => Tile::Trace(Shape::Vertical),
        '-' => Tile::Trace(Shape::Horizontal),
        'F' => Tile::Trace(Shape::F),
        '7' => Tile::Trace(Shape::Seven),
        'L' => Tile::Trace(Shape::L),
        'J' => Tile::Trace(Shape::J),
        other => panic!("Unknown tile {other:?}"),
    }
}

fn neighbour_reply(tile: &Tile, direction: Direction) -> Reply {
    match tile {
        Tile::Obstruction => Reply::Blocked,
        Tile::Damaged => Reply::Optional,
        Tile::Trace(shape) => {
            if shape.has(direction) {
                Reply::Forced
            } else {
                Reply::Blocked
            }
        }
    }
}

fn neighbourhood(grid: &[Vec<Tile>], row: usize, col: usize) -> [Reply; 4] {
    let mut replies = [Reply::Blocked; 4];

    for direction in Direction::ALL {
        let (drow, dcol) = direction.delta();

        let Some(nrow) = row.checked_add_signed(drow) else {
            continue;
        };
        let Some(ncol) = col.checked_add_signed(dcol) else {
            continue;
        };
        let Some(tile) = grid.get(nrow).and_then(|row| row.get(ncol)) else {
            continue;
        };

        replies[direction.index()] = neighbour_reply(tile, direction.opposite());
    }
    replies
}

fn solution(replies: [Reply; 4]) -> Option<Shape> {
    let mut fits = Shape::ALL.iter().copied().filter(|shape| {
        Direction::ALL
            .iter()
            .all(|&direction| replies[direction.index()].allows(shape.has(direction)))
    });

    let first = fits.next()?;
    fits.next().is_none().then_some(first)
}

fn fix(grid: &mut [Vec<Tile>]) {
    loop {
        let mut changed = false;
        for i in 0..grid.len() {
            for j in 0..grid[0].len() {
                let tile_damaged = matches!(grid[i][j], Tile::Damaged);
                if !tile_damaged {
                    continue;
                }
                let replies = neighbourhood(grid, i, j);
                if let Some(shape) = solution(replies) {
                    grid[i][j] = Tile::Trace(shape);
                    changed = true;
                } else {
                    continue;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn calculate_cost(grid: &[Vec<Tile>]) -> i64 {
    let mut cost: i64 = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            cost += match tile {
                Tile::Obstruction => 0,
                Tile::Damaged => 0,
                Tile::Trace(shape) => shape.base_cost() * (1 + i as i64 + 1000 * j as i64),
            }
        }
    }
    cost
}

pub fn part1(input: &str) -> i64 {
    let mut grid: Vec<Vec<Tile>> = input
        .lines()
        .map(|line| line.chars().map(parse_tile).collect())
        .collect();
    fix(&mut grid);
    calculate_cost(&grid)
}

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "\
F-7
|#|
L-J";

    const SAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_tiny() {
        assert_eq!(part1(TINY), 50104);
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 290521);
    }

    #[test]
    fn part1_large() {
        assert_eq!(part1(LARGE), 1853455);
    }

    #[test]
    #[ignore = "Part 2 is not known yet!"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
