use itertools::Itertools;

advent_of_code::solution!(4);

// Different from Day 2's color
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Red => write!(f, "r"),
            Color::Orange => write!(f, "o"),
            Color::Yellow => write!(f, "y"),
            Color::Green => write!(f, "g"),
            Color::Blue => write!(f, "b"),
            Color::Violet => write!(f, "v"),
            Color::Unknown => write!(f, "?"),
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => Self::Unknown,
        }
    }
}

fn parse(input: &str) -> impl Iterator<Item = impl Iterator<Item = Color>> {
    input.lines().map(|l| l.chars().map(Color::from))
}

fn minimum_cost(barcode: &[Color]) -> u64 {
    // Initial solution: let's just brute force through all subsequences of
    // length 1 up to the entire barcode and take the first result we can get.
    (1..=barcode.len())
        .find(|&n| {
            // We're checking some subsequence of size `n` up to the barcode's
            // length. One way to see if the subsequence repeats `n` times is to
            // check if each offset within 0..n has matching characters every
            // `n` characters apart
            (0..n).all(|initial_offset| {
                barcode
                    .iter()
                    .skip(initial_offset)
                    .step_by(n)
                    .filter(|&&color| color != Color::Unknown)
                    .all_equal()
            })
        })
        .expect("Should be some solution to this barcode") as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse(input).map(|l| minimum_cost(&l.collect_vec())).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(minimum_cost(&parse(input).flatten().collect_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
