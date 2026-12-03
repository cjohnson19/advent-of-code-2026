use std::collections::{HashMap, HashSet};

use advent_of_code::Coord;

advent_of_code::solution!(3);

#[derive(Debug, PartialEq, Eq)]
enum Square {
    Empty,
    Tree,
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Square::Empty => write!(f, "."),
            Square::Tree => write!(f, "#"),
        }
    }
}

impl From<char> for Square {
    fn from(value: char) -> Self {
        match value {
            '#' => Square::Tree,
            '.' => Square::Empty,
            c => unreachable!("Invalid puzzle input, found {c}"),
        }
    }
}

fn parse(input: &str) -> impl Iterator<Item = impl Iterator<Item = Square>> {
    input.lines().map(|line| line.chars().map(Square::from))
}

pub fn part_one(input: &str) -> Option<u64> {
    // Stores squares by row
    let mut tree_map: HashMap<usize, Vec<usize>> = HashMap::new();
    let tree_positions: HashSet<Coord> = parse(input)
        .enumerate()
        .flat_map(|(y, it)| {
            it.enumerate()
                .filter_map(move |(x, square)| square.eq(&Square::Tree).then_some((x, y)))
        })
        .collect();

    for (x, y) in tree_positions.iter() {
        tree_map.entry(*y).or_default().push(*x);
    }

    let mut square_count = 0;
    for (y, x_entries) in tree_map {
        for i1 in 0..x_entries.len() {
            for i2 in (i1 + 1)..x_entries.len() {
                let x1 = x_entries[i1];
                let x2 = x_entries[i2];
                let dist = x2.abs_diff(x1);
                // See if there is an entry dist away from x1 and x2
                // We always look downwards to not double count
                if tree_positions.contains(&(x1, y + dist))
                    && tree_positions.contains(&(x2, y + dist))
                {
                    square_count += 1;
                }
            }
        }
    }

    Some(square_count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let tree_positions: HashSet<(i32, i32)> = parse(input)
        .enumerate()
        .flat_map(|(y, it)| {
            it.enumerate().filter_map(move |(x, square)| {
                square.eq(&Square::Tree).then_some((x as i32, y as i32))
            })
        })
        .collect();

    let mut square_count = 0;
    for (x1, y1) in tree_positions.iter() {
        for (x2, y2) in tree_positions.iter() {
            // I want to find the line from top point corner to the next highest
            // other point to the right. Think of it as a the top right line.
            if y2 < y1 || x2 <= x1 {
                continue;
            }
            let y_distance = y2 - y1;
            let x_distance = x2 - x1;
            if y_distance == 0 && x_distance == 0 {
                continue;
            }
            if tree_positions.contains(&(x1 - y_distance, y1 + x_distance))
                && tree_positions.contains(&(x2 - y_distance, y2 + x_distance))
            {
                square_count += 1;
            }
        }
    }

    Some(square_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(
            "#####
#####
#####
#####
#####",
        );
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let non_rotated = part_two(
            "#...#
.....
.....
.....
#...#",
        );
        assert_eq!(non_rotated, Some(1));

        let top_right_line = part_two(
            ".#...
....#
.....
#....
...#.",
        );
        assert_eq!(top_right_line, Some(1));

        let translates_down_left = part_two(
            "....#..
.......
#......
.......
......#
.......
..#....",
        );
        assert_eq!(translates_down_left, Some(1));
    }
}
