use core::fmt;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use advent_of_code::{Coord, Direction, Grid, grid_map, ortho_neighbors};
use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

advent_of_code::solution!(10);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Space {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl fmt::Display for Space {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Crystal => write!(f, "#"),
            Self::Robot => write!(f, "@"),
            Self::Shelter => write!(f, "S"),
        }
    }
}

impl TryFrom<char> for Space {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Path),
            '#' => Ok(Self::Crystal),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => Err(format!("Unrecognized space value {value}")),
        }
    }
}

fn parse(input: &str) -> Result<Vec<Grid<Space>>, String> {
    input
        .split("\n\n")
        .map(|grid_str| {
            grid_map(
                grid_str
                    .lines()
                    .map(|line| line.chars().collect_vec())
                    .collect_vec(),
            )
        })
        .collect::<Result<_, _>>()
}

fn bfs(g: &Grid<Space>, start: Coord<i64>) -> Option<(u64, Vec<Direction>)> {
    let mut q = VecDeque::from([(start, vec![], 0)]);
    let mut visited_positions: HashSet<Coord<i64>> = HashSet::from([start]);
    while let Some((pos, moves, cost)) = q.pop_front() {
        if let Some(Space::Shelter) = g.contents.get(&pos) {
            return Some((cost, moves));
        }
        let new_paths = ortho_neighbors(pos, g.width, g.height)
            .filter(|(p, _)| !visited_positions.contains(p))
            .filter(|(p, _)| {
                g.contents
                    .get(p)
                    .is_some_and(|x| *x == Space::Path || *x == Space::Shelter)
            })
            .map(|(p, dir)| (p, [moves.clone().as_slice(), &[dir]].concat(), cost + 1))
            .collect_vec();

        visited_positions.extend(new_paths.iter().map(|(p, _, _)| p));
        q.extend(new_paths);
    }
    None
}

fn step(g: &Grid<Space>, p: &Coord<i64>, d: &Direction) -> Coord<i64> {
    let new_position = p.move_dir(d);
    match g.contents.get(&new_position) {
        Some(Space::Crystal) | None => *p,
        _ => new_position,
    }
}

fn heuristic_values(g: &Grid<Space>) -> HashMap<Coord<i64>, u64> {
    let mut h_values: HashMap<Coord<i64>, u64> = HashMap::new();
    g.contents
        .iter()
        .filter(|(_, s)| **s == Space::Shelter)
        .for_each(|(start, _)| {
            let mut q = VecDeque::from([(*start, 0)]);
            h_values.insert(*start, 0);
            while let Some((pos, cost)) = q.pop_front() {
                h_values.entry(pos).or_insert(cost);
                let new_paths = ortho_neighbors(pos, g.width, g.height)
                    .filter(|(p, _)| !h_values.contains_key(p))
                    .filter(|(p, _)| g.contents.get(p).is_some_and(|x| *x != Space::Crystal))
                    .map(|(p, _)| (p, cost + 1))
                    .collect_vec();

                q.extend(new_paths);
            }
        });
    h_values
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PositionGroup(Vec<Coord<i64>>, u64, u64);

impl PositionGroup {
    fn from_positions(
        p: Vec<Coord<i64>>,
        heuristic_costs: &HashMap<Coord<i64>, u64>,
        actual_cost: u64,
    ) -> Self {
        let cost = p
            .iter()
            .map(|space| heuristic_costs.get(space).unwrap())
            .max()
            .unwrap();
        Self(p, *cost, actual_cost)
    }
}

impl PartialOrd for PositionGroup {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PositionGroup {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.2 + self.1).cmp(&(other.1 + other.2))
    }
}

fn a_star_broadcast(g: &Grid<Space>) -> Option<u64> {
    let initial_positions: Vec<_> = g
        .contents
        .iter()
        .filter(|(_, s)| **s == Space::Robot)
        .map(|(p, _)| *p)
        .collect();
    let heuristic_costs = heuristic_values(g);
    let mut open_set: BinaryHeap<_> = BinaryHeap::from([Reverse(PositionGroup::from_positions(
        initial_positions.clone(),
        &heuristic_costs,
        0,
    ))]);
    let mut seen_groups: HashSet<Vec<Coord<i64>>> = HashSet::new();

    while let Some(Reverse(PositionGroup(positions, _, cost))) = open_set.pop() {
        if !seen_groups.insert(positions.clone()) {
            continue;
        }
        if positions
            .iter()
            .all(|pos| g.contents.get(pos).is_some_and(|s| *s == Space::Shelter))
        {
            return Some(cost);
        }
        seen_groups.insert(positions.clone());

        let next_positions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .iter()
        .map(|dir| {
            Reverse(PositionGroup::from_positions(
                positions
                    .iter()
                    .map(|coord| step(g, coord, dir))
                    .collect_vec(),
                &heuristic_costs,
                cost + 1,
            ))
        });
        open_set.extend(next_positions);
    }

    None
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        parse(input)
            .ok()?
            .iter()
            .map(|grid| {
                grid.contents
                    .iter()
                    .filter(|(_, v)| **v == Space::Robot)
                    .map(|(p, _)| bfs(grid, *p).unwrap())
                    .map(|(c, _)| c)
                    .sum::<u64>()
            })
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        parse(input)
            .ok()?
            .par_iter()
            .map(|grid| a_star_broadcast(grid).unwrap())
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }

    #[test]
    fn test_h() {
        let res = heuristic_values(
            &parse(
                &"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################",
            )
            .unwrap()[0],
        );
        println!("{res:?}");
    }
}
