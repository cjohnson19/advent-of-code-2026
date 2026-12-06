use core::fmt;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
};

use advent_of_code::Coord;
use chumsky::{IterParser, Parser, primitive::just, text};
use itertools::Itertools;
use z3::{Solver, ast::Int};

advent_of_code::solution!(6);

fn abs(x: &Int) -> Int {
    let zero = Int::from_i64(0);
    x.ge(&zero).ite(x, &x.unary_minus())
}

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

fn unique_position(
    node: u64,
    known: &HashMap<u64, (u64, u64)>,
    graph: &Graph<u64>,
) -> Option<(u64, u64)> {
    let solver = Solver::new();
    let x = Int::fresh_const("x");
    let y = Int::fresh_const("y");
    solver.assert(x.ge(0));
    solver.assert(y.ge(0));

    for (id, &(kx, ky)) in known {
        let d = graph.distance(node, *id).unwrap() as u64;
        let (kx, ky) = (Int::from_u64(kx), Int::from_u64(ky));
        solver.assert((abs(&(&x - &kx)) + abs(&(&y - &ky))).eq(d));
    }

    let sols: Vec<_> = solver.solutions((x, y), true).take(2).collect();
    match sols.as_slice() {
        [(sx, sy)] => Some((sx.as_u64()?, sy.as_u64()?)),
        _ => None,
    }
}

pub fn part_two(input: &str) -> Option<Coord<u64>> {
    let graph = Graph::new(parser().parse(input).unwrap());

    let goal_id = 2026;
    let solver = Solver::new();
    let mut known: HashMap<u64, (u64, u64)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let goal_x = Int::fresh_const("gx");
    let goal_y = Int::fresh_const("gy");
    solver.assert(goal_x.gt(0));
    solver.assert(goal_y.gt(0));

    loop {
        if let Some(&(x, y)) = known.get(&goal_id) {
            return Some(Coord { x, y });
        }

        let newly: Vec<(u64, (u64, u64))> = graph
            .graph
            .keys()
            .filter(|id| !known.contains_key(*id))
            .filter_map(|id| unique_position(*id, &known, &graph).map(|p| (*id, p)))
            .collect();

        if newly.is_empty() {
            return None;
        }
        known.extend(newly);
    }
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coord { x: 12, y: 22 }));
    }
}
