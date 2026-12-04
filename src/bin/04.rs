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
    'outer: for i in 1..=barcode.len() {
        let chunks = barcode.iter().chunks(i);
        let mut initial_chunk: Vec<_> = (0..i).map(|_| Color::Unknown).collect();
        for chunk in &chunks {
            if let Some(new_chunk) = initial_chunk
                .iter()
                .zip(chunk)
                .map(|(a, b)| matching_color(*a, *b))
                .collect::<Option<Vec<_>>>()
            {
                initial_chunk = new_chunk;
            } else {
                // this version fails, so go to the next subsequence size
                continue 'outer;
            };
        }
        // If here, matches were found for all parts, and we can return the len
        // here because that is the minimum repeating seq count
        return i as u64;
    }
    unreachable!(
        "Failed to find any printable setup for {}, but the entire seq should be a printable version",
        barcode.iter().join("")
    );
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse(input).map(|l| minimum_cost(&l.collect_vec())).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(minimum_cost(&parse(input).flatten().collect_vec()))
}

/// Returns the most general color which matches `c1` and `c1` if there is one,
/// otherwise it returns `None`.
fn matching_color(c1: Color, c2: Color) -> Option<Color> {
    match (c1, c2) {
        (Color::Unknown, _) => Some(c2),
        (_, Color::Unknown) => Some(c1),
        (a, b) if a == b => Some(a),
        _ => None,
    }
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
