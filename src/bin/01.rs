use std::cmp::Reverse;

use advent_of_code::Counter;

advent_of_code::solution!(1);

fn parse(input: &str) -> impl Iterator<Item = u64> {
    input.lines().map(|l| l.parse().unwrap())
}

pub fn part_one(input: &str) -> Option<u64> {
    let counter = parse(input).counter::<u64>();

    let mut counts = counter.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, v)| Reverse(*v));

    Some(counts.into_iter().take(3).map(|(v, _)| v).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let counter = parse(input).counter::<u64>();

    let mut counts = counter.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, v)| *v);

    Some(counts.into_iter().take(3).map(|(v, _)| v).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
