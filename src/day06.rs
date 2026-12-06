//! Day 6: Obscured Airfield.
//!
//! Part 1: Each line of the manual names a light, a dash, and the lights wired
//! to it. Wires are undirected and a line is not necessarily exhaustive, so the
//! grid's edges are the union over every line. The lights form a square grid,
//! each wired only to its orthogonal neighbours; report the ID of the light at
//! the grid's centre.
//!
//! Part 2:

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

pub fn part2(_input: &str) -> i64 {
    unimplemented!("Part 2 is not implemented yet!")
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

    #[test]
    #[ignore = "Part 2 is not known yet!"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
