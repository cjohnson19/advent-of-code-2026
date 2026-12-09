use chumsky::{Parser, primitive::just, text};
use itertools::Itertools;

advent_of_code::solution!(8);

struct PasswordInfo<'src> {
    seed: &'src str,
    start: usize,
    length: usize,
}

fn parser<'src>() -> impl Parser<'src, &'src str, PasswordInfo<'src>> {
    let number = text::int(10).from_str::<usize>().unwrapped();
    just("Seed:")
        .ignore_then(text::ident().padded_by(text::inline_whitespace()))
        .then_ignore(text::newline())
        .then_ignore(just("Password start:"))
        .then(number.padded_by(text::inline_whitespace()))
        .then_ignore(text::newline())
        .then_ignore(just("Password length:"))
        .then(number.padded())
        .map(|((seed, start), length)| PasswordInfo {
            seed,
            start,
            length,
        })
}

fn chunk_range_start(len: usize, n: usize) -> usize {
    len + 1 + n * (n - 1) / 2
}

fn find_position_char(word: &str, pos: usize) -> char {
    let len = word.len();
    let mut p = pos;
    while p > len {
        let n = (1..)
            .map(|x| (x, chunk_range_start(len, x)))
            .take_while(|&(_, start)| start <= p)
            .map(|(n, _)| n)
            .last()
            .unwrap();
        p = (2 * n - 1) - (p - chunk_range_start(len, n));
    }
    word.as_bytes()[p - 1] as char
}

// Naive solution for part one, should be enough
fn step_password(pass: &mut Vec<char>, step: usize) -> () {
    let mut s = pass
        .as_slice()
        .into_iter()
        .skip(step)
        .take(step + 1)
        .rev()
        .copied()
        .collect_vec();
    pass.append(&mut s);
}

pub fn part_one(input: &str) -> Option<String> {
    let info = parser().parse(input).unwrap();
    let mut password = info.seed.chars().collect_vec();
    let mut step = 0;

    while password.len() < (info.start + info.length) {
        step_password(&mut password, step);
        step += 1;
    }

    let res = &password[info.start - 1..][..info.length];

    Some(res.iter().collect())
}

pub fn part_two(input: &str) -> Option<String> {
    let info = parser().parse(input).unwrap();
    let info = PasswordInfo {
        start: info.start + 100000000000000,
        ..info
    };

    Some(
        (info.start..info.start + info.length)
            .map(|p| find_position_char(info.seed, p))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_one_distinct() {
        let result = part_one(
            "Seed: abcde
Password start: 6
Password length: 3",
        );
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }

    #[test]
    fn chunk_ranges() {
        let v: Vec<_> = (1..=5).map(|n| chunk_range_start(5, n)).collect();
        assert_eq!(v, vec![6, 7, 9, 12, 16])
    }
}
