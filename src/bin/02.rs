use advent_of_code::Counter;

advent_of_code::solution!(2);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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

impl Waypoint {
    const CYCLE_LENGTH: u64 = 6;

    fn distance_to(self, next: Self) -> u64 {
        match (next as u64 + Self::CYCLE_LENGTH - self as u64) % Self::CYCLE_LENGTH {
            0 => Self::CYCLE_LENGTH,
            d => d,
        }
    }
}

fn parse(input: &str) -> impl Iterator<Item = Waypoint> {
    input.trim().chars().map(Waypoint::from)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, dist) = parse(input).fold((Waypoint::Red, 0), |(curr, d), next| {
        (next, d + curr.distance_to(next))
    });
    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = parse(input).counter::<u64>();
    let (_, dist) = [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ]
    .into_iter()
    .fold((Waypoint::Red, 0), |(pos, dist), color| {
        match counts.get(&color) {
            Some(n) => (
                color,
                dist + pos.distance_to(color) + ((n - 1) * Waypoint::CYCLE_LENGTH),
            ),
            None => (pos, dist),
        }
    });

    Some(dist)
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
    fn test_part_two_simple() {
        let res = part_two("vrvbvg");
        assert_eq!(res, Some(33));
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
