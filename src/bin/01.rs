use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

fn parse(input: &str) -> Vec<u64> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let nums = parse(input);
    let mut counter = HashMap::new();

    for num in nums {
        let entry = counter.entry(num).or_insert(0);
        *entry += 1;
    }

    let mut counts = counter.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, v)| Reverse(*v));

    Some(counts.into_iter().take(3).map(|(v, _)| v).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums = parse(input);
    let mut counter = HashMap::new();

    for num in nums {
        let entry = counter.entry(num).or_insert(0);
        *entry += 1;
    }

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
