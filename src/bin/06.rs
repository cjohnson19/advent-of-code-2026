use core::fmt;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
};

use advent_of_code::{Coord, ortho_neighbors};
use chumsky::{IterParser, Parser, primitive::just, text};
use itertools::Itertools;

advent_of_code::solution!(6);

fn parser<'src>() -> impl Parser<'src, &'src str, HashMap<u64, HashSet<u64>>> {
    let digits = text::int(10);
    let number = digits.from_str::<u64>().unwrapped();
    let comma_separated = number.separated_by(just(',')).collect::<HashSet<u64>>();

    number
        .then_ignore(just('-'))
        .then(comma_separated)
        .separated_by(text::newline())
        .allow_trailing()
        .collect::<HashMap<u64, HashSet<u64>>>()
}

struct Graph<T>
where
    T: PartialEq + Eq + std::hash::Hash + Copy,
{
    graph: HashMap<T, HashSet<T>>,
    /// Cache distance values we get, naively
    distances: RefCell<HashMap<(T, T), u64>>,
}

impl<T> Graph<T>
where
    T: PartialEq + Eq + std::hash::Hash + Copy + fmt::Display,
{
    fn new(g: HashMap<T, HashSet<T>>) -> Self {
        let mut output = HashMap::new();
        for (node, connections) in g {
            for connection in connections {
                let node_entry: &mut HashSet<T> = output.entry(node).or_default();
                node_entry.insert(connection);
                let connection_entry = output.entry(connection).or_default();
                connection_entry.insert(node);
            }
        }

        Self {
            graph: output,
            distances: RefCell::new(HashMap::default()),
        }
    }

    fn neighbors(&self, v: &T) -> impl Iterator<Item = T> {
        self.graph.get(v).cloned().unwrap_or_default().into_iter()
    }

    fn neighbor_count(&self, v: T) -> u64 {
        self.graph
            .get(&v)
            .map_or(0, |s| s.len().try_into().unwrap())
    }

    fn distance(&self, start: T, end: T) -> Option<u64> {
        let mut queue = VecDeque::from([(start, 0)]);
        let mut seen = HashSet::new();

        if let Some(v) = self.distances.borrow().get(&(start, end)) {
            return Some(*v);
        }
        if let Some(v) = self.distances.borrow().get(&(end, start)) {
            return Some(*v);
        }

        while let Some((node, dist)) = queue.pop_front() {
            if node == end {
                self.distances.borrow_mut().insert((start, end), dist);
                self.distances.borrow_mut().insert((end, start), dist);
                return Some(dist);
            }
            if !seen.insert(node) {
                continue;
            }

            for neighbor in self.neighbors(&node) {
                if !seen.contains(&neighbor) {
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }

        None
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let g = Graph::new(parser().parse(input).unwrap());

    let corners: Vec<u64> = g
        .graph
        .keys()
        .filter(|v| g.neighbor_count(**v) == 2)
        .copied()
        .collect();

    g.graph
        .keys()
        .find(|&node| corners.iter().map(|c| g.distance(*node, *c)).all_equal())
        .copied()
}

fn compatible_position(
    graph: &Graph<u64>,
    node: u64,
    possible_position: &Coord<u64>,
    known_positions: &HashMap<u64, Coord<u64>>,
) -> bool {
    known_positions.iter().all(|(known_id, known_coord)| {
        graph.distance(*known_id, node).unwrap()
            == possible_position.manhattan_distance(known_coord)
    })
}

fn part_two_helper(
    g: Graph<u64>,
    goal_node: u64,
    mut known_positions: HashMap<u64, Coord<u64>>,
) -> Option<Coord<u64>> {
    loop {
        if let Some(&coord) = known_positions.get(&goal_node) {
            return Some(coord);
        }
        let mut new_discoveries = vec![];
        for (known_node, pos) in known_positions.iter() {
            // We want to see if there is a unique position that we can assign
            // this node. So, we will just try out positions and see if
            for neighbor in g
                .neighbors(known_node)
                .filter(|node| !known_positions.contains_key(node))
            {
                if let Ok(pos) = ortho_neighbors(*pos, i64::MAX as u64, i64::MAX as u64)
                    .map(|(possible_position, _)| possible_position)
                    .filter(|possible_position| {
                        compatible_position(&g, neighbor, possible_position, &known_positions)
                    })
                    .exactly_one()
                {
                    new_discoveries.push((neighbor, pos));
                }
            }
        }
        if new_discoveries.is_empty() {
            return None;
        }
        known_positions.extend(new_discoveries);
    }
}

pub fn part_two(input: &str) -> Option<Coord<u64>> {
    let graph = Graph::new(parser().parse(input).unwrap());

    let goal_id = 2026;
    let known: HashMap<u64, Coord<u64>> = HashMap::from([
        (1, Coord { x: 47, y: 30 }),
        (2, Coord { x: 29, y: 59 }),
        (3, Coord { x: 56, y: 35 }),
    ]);

    part_two_helper(graph, goal_id, known)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_distances() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let graph = Graph::new(parser().parse(&input).unwrap());
        assert_eq!(graph.distance(6, 6), Some(0));
        assert_eq!(graph.distance(6, 9), Some(1));
        assert_eq!(graph.distance(8, 7), Some(1));
        assert_eq!(graph.distance(4, 7), Some(4));
        assert_eq!(graph.distance(7, 4), Some(4));
    }

    #[test]
    #[ignore = "Part two has test data that differs from real input"]
    fn test_part_two() {
        let s = advent_of_code::template::read_file("examples", DAY);
        let graph = Graph::new(parser().parse(&s).unwrap());
        let known_positions: HashMap<u64, Coord<u64>> = HashMap::from([
            (1, Coord { x: 11, y: 20 }),
            (2, Coord { x: 10, y: 22 }),
            (3, Coord { x: 12, y: 20 }),
        ]);
        let result = part_two_helper(graph, 7, known_positions);
        assert_eq!(result, Some(Coord { x: 12, y: 22 }));
    }
}
