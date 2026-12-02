use std::{fmt::format, ops::Sub, str::FromStr};

advent_of_code::solution!(2);

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            c => unreachable!("Invalid puzzle input, found {c}"),
        }
    }
}

impl Sub for Waypoint {
    type Output = usize;

    fn sub(self, rhs: Self) -> Self::Output {
        self.index() - rhs.index()
    }
}

impl Waypoint {
    fn index(&self) -> usize {
        *self as usize
    }

    fn distance_to(self, next: Self) -> usize {
        if next > self {
            next - self
        } else if next == self {
            6
        } else {
            6 - (self - next)
        }
    }
}

fn parse(input: &str) -> impl Iterator<Item = Waypoint> {
    input.trim().chars().map(Waypoint::from)
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        parse(input)
            .fold((Waypoint::Red, 0), |(curr, d), next| {
                (next, d + curr.distance_to(next))
            })
            .1 as u64,
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut v: Vec<_> = parse(input).collect();
    v.sort_by_key(|w| match w {
        Waypoint::Red => 0,
        Waypoint::Orange => 5,
        Waypoint::Yellow => 4,
        Waypoint::Green => 3,
        Waypoint::Blue => 2,
        Waypoint::Violet => 1,
    });

    Some(
        v.into_iter()
            .fold((Waypoint::Red, 0), |(curr, d), next| {
                (next, d + curr.distance_to(next))
            })
            .1 as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_simple() {
        let res = part_one("roygbv");
        assert_eq!(res, Some(11));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
