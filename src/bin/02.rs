use advent_of_code::Counter;

advent_of_code::solution!(2);

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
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
    fn index(&self) -> usize {
        *self as usize
    }

    fn distance_to(self, next: Self) -> usize {
        if next > self {
            next.index() - self.index()
        } else if next == self {
            6
        } else {
            6 - (self.index() - next.index())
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
    Some(dist as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = parse(input).counter();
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
            Some(n) => (color, dist + pos.distance_to(color) + ((n - 1) * 6)),
            None => (pos, dist),
        }
    });

    Some(dist as u64)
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
