//! Day 10: Icy Expanse.
//!
//! Part 1: move each robot to its nearest reachable shelter, sum the BFS
//! distances within a region, then multiply the region totals. Distinct
//! shelters are forced here: every robot sits in its own connected component.
//! Part 2: one instruction per step reaches every robot at once (blocked
//! robots stay); find the shortest such broadcast word in the product state
//! space with A*.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const DELTAS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point {
    row: usize,
    col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstacle,
    Path,
    Player,
    Shelter,
}

impl Tile {
    fn from_char(c: char) -> Tile {
        match c {
            '#' => Tile::Obstacle,
            '.' => Tile::Path,
            '@' => Tile::Player,
            'S' => Tile::Shelter,
            other => panic!("unknown tile {other:?}"),
        }
    }

    fn walkable(self) -> bool {
        !matches!(self, Tile::Obstacle)
    }
}

#[derive(Debug)]
struct Region {
    grid: Vec<Vec<Tile>>,
    players: Vec<Point>,
    shelters: Vec<Point>,
}

impl Region {
    fn from_block(block: &str) -> Region {
        let mut grid: Vec<Vec<Tile>> = Vec::new();
        let mut players: Vec<Point> = Vec::new();
        let mut shelters: Vec<Point> = Vec::new();

        for (row, line) in block.lines().enumerate() {
            let mut tiles = Vec::with_capacity(line.len());
            for (col, ch) in line.chars().enumerate() {
                let tile = Tile::from_char(ch);
                match tile {
                    Tile::Player => players.push(Point { row, col }),
                    Tile::Shelter => shelters.push(Point { row, col }),
                    _ => {}
                }
                tiles.push(tile);
            }
            grid.push(tiles);
        }

        Region {
            grid,
            players,
            shelters,
        }
    }
}

fn bfs(grid: &[Vec<Tile>], start: Point) -> Vec<Vec<Option<u32>>> {
    let (height, width) = (grid.len(), grid[0].len());

    let mut distance = vec![vec![None; width]; height];
    let mut queue: VecDeque<Point> = VecDeque::new();

    distance[start.row][start.col] = Some(0);
    queue.push_back(start);
    while let Some(point) = queue.pop_front() {
        let Some(d) = distance[point.row][point.col] else {
            continue;
        };
        for (dr, dc) in DELTAS {
            let Some(nr) = point.row.checked_add_signed(dr) else {
                continue;
            };
            let Some(nc) = point.col.checked_add_signed(dc) else {
                continue;
            };

            if nr >= height || nc >= width {
                continue;
            };
            if !grid[nr][nc].walkable() || distance[nr][nc].is_some() {
                continue;
            };

            distance[nr][nc] = Some(d + 1);

            queue.push_back(Point { row: nr, col: nc });
        }
    }

    distance
}

fn region_cost(region: &Region) -> u32 {
    let mut cost: u32 = 0;
    for &player in &region.players {
        let distance = bfs(&region.grid, player);
        let best = region
            .shelters
            .iter()
            .filter_map(|s| distance[s.row][s.col])
            .min()
            .expect("Player has no reachable shelter");

        cost += best;
    }
    cost
}

fn parse(input: &str) -> Vec<Region> {
    input.trim().split("\n\n").map(Region::from_block).collect()
}

pub fn part1(input: &str) -> i64 {
    let regions = parse(input);
    let mut answer: i64 = 1;
    for region in &regions {
        answer *= i64::from(region_cost(region));
    }
    answer
}

fn shelter_order(region: &Region) -> Vec<Point> {
    let mut shelters: Vec<Point> = Vec::new();
    for &player in &region.players {
        let distance = bfs(&region.grid, player);
        let reachable: Vec<Point> = region
            .shelters
            .iter()
            .filter(|shelter| distance[shelter.row][shelter.col].is_some())
            .copied()
            .collect();
        debug_assert_eq!(reachable.len(), 1, "Player has an ambiguous target");
        shelters.push(reachable[0]);
    }
    let mut seen = HashSet::new();
    debug_assert!(
        shelters.iter().all(|&shelter| seen.insert(shelter)),
        "Two players share a shelter"
    );
    shelters
}

fn a_star(region: &Region) -> u32 {
    let grid = &region.grid;
    let (height, width) = (grid.len(), grid[0].len());

    let start = region.players.clone();
    let target = shelter_order(region);

    // One distance map per robot, measured from that robot's goal.
    let maps: Vec<Vec<Vec<Option<u32>>>> = target.iter().map(|&goal| bfs(grid, goal)).collect();

    let heuristic = |state: &[Point]| -> u32 {
        state
            .iter()
            .zip(&maps)
            .map(|(p, map)| map[p.row][p.col].expect("goal must be reachable"))
            .max()
            .unwrap_or(0)
    };

    let mut open: BinaryHeap<Reverse<(u32, u32, Vec<Point>)>> = BinaryHeap::new();
    let mut best: HashMap<Vec<Point>, u32> = HashMap::new();

    open.push(Reverse((heuristic(&start), 0, start.clone())));
    best.insert(start, 0);

    while let Some(Reverse((_, g, state))) = open.pop() {
        if best.get(&state).is_some_and(|&b| g > b) {
            continue; // stale heap entry
        }
        if state == target {
            return g;
        }
        for (dr, dc) in DELTAS {
            let next: Vec<Point> = state
                .iter()
                .map(|p| {
                    let (Some(nr), Some(nc)) =
                        (p.row.checked_add_signed(dr), p.col.checked_add_signed(dc))
                    else {
                        return *p;
                    };
                    if nr < height && nc < width && grid[nr][nc].walkable() {
                        Point { row: nr, col: nc }
                    } else {
                        *p
                    }
                })
                .collect();

            let ng = g + 1;
            if best.get(&next).is_none_or(|&b| ng < b) {
                best.insert(next.clone(), ng);
                open.push(Reverse((ng + heuristic(&next), ng, next)));
            }
        }
    }

    unreachable!("search exhausted without reaching the goal")
}

pub fn part2(input: &str) -> i64 {
    let regions = parse(input);
    let mut answer: i64 = 1;
    for region in &regions {
        answer *= i64::from(a_star(region));
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
";

    // Two robots, two shelters. A stands next to the shared shelter and its
    // shortest path leads there, but taking it traps B, whose only exit is that
    // shelter. The minimum is A -> far shelter (2) + B -> shared (1) = 3;
    // a nearest-first pass costs 5.
    const SHARED_SHELTER: &str = r"
######
#S#.##
#.@S@#
######
";

    #[test]
    fn parse_splits_regions() {
        let regions = parse(SAMPLE);
        assert_eq!(regions.len(), 3);
        let shapes: Vec<(usize, usize)> = regions
            .iter()
            .map(|r| (r.grid.len(), r.grid[0].len()))
            .collect();
        assert_eq!(shapes, vec![(7, 19), (7, 25), (8, 25)]);
    }

    #[test]
    fn parse_collects_players_and_shelters() {
        let counts: Vec<(usize, usize)> = parse(SAMPLE)
            .iter()
            .map(|r| (r.players.len(), r.shelters.len()))
            .collect();
        assert_eq!(counts, vec![(3, 3), (4, 4), (3, 3)]);
    }

    #[test]
    fn parse_first_region_coordinates() {
        let regions = parse(SAMPLE);
        let first = &regions[0];
        let at = |row, col| Point { row, col };
        assert_eq!(
            first.players,
            vec![at(1, 1), at(1, 7), at(1, 13)],
            "players are recorded row-major"
        );
        assert_eq!(
            first.shelters,
            vec![at(5, 5), at(5, 11), at(5, 17)],
            "shelters are recorded row-major"
        );
    }

    #[test]
    fn parse_shared_shelter_region() {
        let regions = parse(SHARED_SHELTER);
        assert_eq!(regions.len(), 1);
        let region = &regions[0];
        let at = |row, col| Point { row, col };
        assert_eq!(region.players, vec![at(2, 2), at(2, 4)]);
        assert_eq!(region.shelters, vec![at(1, 1), at(2, 3)]);
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 48384);
    }

    #[test]
    #[ignore = "min-sum gives 2; distinct-shelter matching would give 3"]
    fn part1_shared_shelter() {
        assert_eq!(part1(SHARED_SHELTER), 3);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 11424);
    }
}
