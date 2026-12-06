//! Day 6: Obscured Airfield.
//!
//! Part 1: Each line of the manual names a light, a dash, and the lights wired
//! to it. Wires are undirected and a line is not necessarily exhaustive, so the
//! grid's edges are the union over every line. The lights form a square grid,
//! each wired only to its orthogonal neighbours; report the ID of the light at
//! the grid's centre.
//!
//! Part 2: Fix the grid's orientation in the plane by placing lights 1, 2 and
//! 3 at the statement's coordinates, using one of the eight rotations and
//! reflections of the square, and report the coordinates of light 2026.
//! Connected lights are a unit apart, so the grid graph's shortest-path
//! distance between two lights equals their Manhattan distance.

use std::collections::{HashMap, HashSet};

fn parse(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let (left, right) = line.split_once('-').expect("Every line has a dash");

        let light: u32 = left.parse().expect("Light ID is a number");
        let neighbours: HashSet<u32> = right
            .split(',')
            .map(|s| s.parse().expect("Neighbour ID is a number"))
            .collect();
        for neighbour in neighbours {
            graph.entry(light).or_default().insert(neighbour);
            graph.entry(neighbour).or_default().insert(light);
        }
    }
    graph
}

fn middle(graph: &mut HashMap<u32, HashSet<u32>>) -> u32 {
    while graph.len() > 1 {
        let doomed: Vec<u32> = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() < 4)
            .map(|(&light, _)| light)
            .collect();
        for light in doomed {
            let neighbours = graph.remove(&light).expect("Graph has still this light");
            for neighbour in neighbours {
                if let Some(set) = graph.get_mut(&neighbour) {
                    set.remove(&light);
                }
            }
        }
    }
    *graph
        .keys()
        .next()
        .expect("There is exactly one light in the graph")
}

pub fn part1(input: &str) -> i64 {
    let mut graph = parse(input);
    middle(&mut graph) as i64
}

/// The statement's coordinates for lights 1, 2 and 3, and the light whose
/// coordinates it asks for.
const ANCHORS: [(u32, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const TARGET: u32 = 2026;

/// One of the eight rotations and reflections of the square.
type Symmetry = fn((i64, i64)) -> (i64, i64);

/// The eight symmetries: four quarter turns, each with and without a flip.
/// Generated from two operations rather than listed by hand.
fn symmetries() -> [Symmetry; 8] {
    [
        |p| rotate(0, p),
        |p| rotate(1, p),
        |p| rotate(2, p),
        |p| rotate(3, p),
        |p| rotate(0, flip(p)),
        |p| rotate(1, flip(p)),
        |p| rotate(2, flip(p)),
        |p| rotate(3, flip(p)),
    ]
}

fn rotate(quarters: u8, p: (i64, i64)) -> (i64, i64) {
    let mut q = p;
    for _ in 0..quarters {
        q = (-q.1, q.0);
    }
    q
}

fn flip(p: (i64, i64)) -> (i64, i64) {
    (p.0, -p.1)
}

/// The side of the square grid, which is the square root of its light count.
fn grid_side(light_count: usize) -> i64 {
    let mut side = 1;
    while ((side * side) as usize) < light_count {
        side += 1;
    }
    side
}

/// Relative coordinates for every light, with a corner at the origin and the
/// whole grid in `0..side`. Which of the eight symmetries this picks is
/// arbitrary; `fit` resolves it against the anchors.
fn embed(graph: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, (i64, i64)> {
    let side = grid_side(graph.len());

    // Only a corner has two neighbours, so degree two picks one out. Its two
    // arms are perpendicular, which is what makes the 2x2 seed rigid.
    let corner = *graph
        .iter()
        .find(|(_, neighbours)| neighbours.len() == 2)
        .map(|(light, _)| light)
        .expect("a square grid has four corners");

    let mut arms = graph[&corner].iter().copied();
    let x_arm = arms.next().expect("a corner has two neighbours");
    let y_arm = arms.next().expect("a corner has two neighbours");

    // The arms meet again at the square's fourth corner.
    let diagonal = *graph[&x_arm]
        .iter()
        .find(|&&light| light != corner && graph[&y_arm].contains(&light))
        .expect("the two arms of a corner share a diagonal light");

    let mut coords: HashMap<u32, (i64, i64)> = HashMap::from([
        (corner, (0, 0)),
        (x_arm, (1, 0)),
        (y_arm, (0, 1)),
        (diagonal, (1, 1)),
    ]);
    let mut used: HashSet<(i64, i64)> = coords.values().copied().collect();

    // Every round forces any light whose placed neighbours leave it one spot.
    // A valid placement must put it in that spot, so a singleton is a
    // deduction, not a guess.
    while coords.len() < graph.len() {
        let mut progress = false;
        for (&light, neighbours) in graph.iter() {
            if coords.contains_key(&light) {
                continue;
            }
            if let Some(spot) = unique_spot(neighbours, &coords, &used, side) {
                coords.insert(light, spot);
                used.insert(spot);
                progress = true;
            }
        }
        assert!(progress, "the grid is too loose to place every light");
    }

    coords
}

/// The coordinate one step from every placed neighbour of `light`, or `None`
/// when that set is empty or still has more than one member.
fn unique_spot(
    neighbours: &HashSet<u32>,
    coords: &HashMap<u32, (i64, i64)>,
    used: &HashSet<(i64, i64)>,
    side: i64,
) -> Option<(i64, i64)> {
    let placed: Vec<(i64, i64)> = neighbours
        .iter()
        .filter_map(|light| coords.get(light).copied())
        .collect();
    let &(x, y) = placed.first()?;

    let mut found = None;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let spot = (x + dx, y + dy);
        if spot.0 < 0 || spot.0 >= side || spot.1 < 0 || spot.1 >= side {
            continue;
        }
        if used.contains(&spot) {
            continue;
        }
        if !placed
            .iter()
            .all(|&(px, py)| (spot.0 - px).abs() + (spot.1 - py).abs() == 1)
        {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(spot);
    }
    found
}

/// The symmetry and offset that put lights 1, 2 and 3 on their coordinates.
fn fit(
    embedded: &HashMap<u32, (i64, i64)>,
    anchors: [(u32, (i64, i64)); 3],
) -> (Symmetry, (i64, i64)) {
    let [(first, first_at), (second, second_at), (third, third_at)] = anchors;

    let mut candidates = symmetries().into_iter().filter_map(|symmetry| {
        // Anchor 1 fixes the offset, so each symmetry yields one candidate.
        let (x, y) = symmetry(embedded[&first]);
        let offset = (first_at.0 - x, first_at.1 - y);
        let places = |light: u32, at: (i64, i64)| {
            let (x, y) = symmetry(embedded[&light]);
            (x + offset.0, y + offset.1) == at
        };
        (places(second, second_at) && places(third, third_at)).then_some((symmetry, offset))
    });

    let fit = candidates
        .next()
        .expect("some symmetry places all three anchors");
    assert!(
        candidates.next().is_none(),
        "three non-collinear anchors pin down exactly one symmetry"
    );
    fit
}

fn coordinates(
    graph: &HashMap<u32, HashSet<u32>>,
    anchors: [(u32, (i64, i64)); 3],
    target: u32,
) -> (i64, i64) {
    let embedded = embed(graph);
    let (symmetry, (dx, dy)) = fit(&embedded, anchors);
    let (x, y) = symmetry(embedded[&target]);
    (x + dx, y + dy)
}

pub fn part2(input: &str) -> String {
    let graph = parse(input);
    let (x, y) = coordinates(&graph, ANCHORS, TARGET);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn parse_size_test() {
        let graph = parse(SAMPLE);
        assert_eq!(graph.len(), 9);
    }

    #[test]
    fn parse_symmetry_test() {
        let graph = parse(SAMPLE);
        assert_eq!(graph.values().map(HashSet::len).sum::<usize>(), 24);
    }

    #[test]
    fn parse_union_test() {
        let graph = parse(SAMPLE);
        assert_eq!(graph[&6], HashSet::from([1, 5, 8, 9]));
    }

    #[test]
    fn parse_completeness_test() {
        let graph = parse(SAMPLE);
        assert_eq!(graph[&2], HashSet::from([5, 9]));
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), 6);
    }

    /// The embedding must be a grid: a bijection onto the `side x side` block,
    /// with an edge exactly where two lights are one step apart. Both checks
    /// are orientation-free, so they pass whichever of the eight symmetries
    /// `embed` happens to pick.
    #[test]
    fn embed_is_a_grid() {
        let graph = parse(SAMPLE);
        let placed = embed(&graph);
        assert_eq!(placed.len(), graph.len());

        let mut spots: Vec<(i64, i64)> = placed.values().copied().collect();
        spots.sort_unstable();
        spots.dedup();
        assert_eq!(spots.len(), graph.len(), "two lights share a coordinate");
        assert!(
            spots
                .iter()
                .all(|&(x, y)| (0..3).contains(&x) && (0..3).contains(&y)),
            "a coordinate falls outside the 3x3 block"
        );

        for (&light, neighbours) in graph.iter() {
            for (&other, &spot) in placed.iter() {
                let (x, y) = placed[&light];
                let step = (spot.0 - x).abs() + (spot.1 - y).abs();
                assert_eq!(
                    step == 1,
                    neighbours.contains(&other),
                    "lights {light} and {other}"
                );
            }
        }
    }

    /// The statement's part 2 example uses its own anchors, on the same 3x3
    /// sample grid, and its own light to report.
    const EXAMPLE_ANCHORS: [(u32, (i64, i64)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    /// The example's whole placement, not just the light it reports. The grid
    /// is 3x3 and the anchors force it into x in 10..=12 and y in 20..=22, so
    /// these nine pairs are a bijection onto that block: a fit that is right
    /// for light 7 but wrong elsewhere shows up here, and a repeated or
    /// missing coordinate shows up as a duplicate.
    const EXAMPLE_PLACEMENT: [(u32, (i64, i64)); 9] = [
        (1, (11, 20)),
        (2, (10, 22)),
        (3, (12, 20)),
        (4, (10, 20)),
        (5, (11, 22)),
        (6, (11, 21)),
        (7, (12, 22)),
        (8, (12, 21)),
        (9, (10, 21)),
    ];

    #[test]
    fn places_the_example_grid() {
        let graph = parse(SAMPLE);
        for &(light, expected) in EXAMPLE_PLACEMENT.iter() {
            assert_eq!(
                coordinates(&graph, EXAMPLE_ANCHORS, light),
                expected,
                "light {light}"
            );
        }
    }
}
