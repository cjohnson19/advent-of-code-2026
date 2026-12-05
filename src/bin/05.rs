use std::collections::HashSet;

use chumsky::{
    IterParser, Parser,
    primitive::{choice, just},
    text,
};
use itertools::{Itertools, repeat_n};

advent_of_code::solution!(5);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction<'a> {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(&'a str, &'a str),
    Octal,
    Bksp,
}

fn parser<'src>() -> impl Parser<'src, &'src str, Vec<Instruction<'src>>> {
    let digits = text::int(10);
    let number = digits.from_str::<u64>().unwrapped();
    choice((
        just("bksp").to(Instruction::Bksp),
        just("oct").to(Instruction::Octal),
        just('/').ignore_then(number).map(Instruction::Div),
        just('*').ignore_then(number).map(Instruction::Mul),
        digits
            .then_ignore(just("->"))
            .then(digits)
            .map(|(a, b)| Instruction::Replace(a, b)),
        number.map(Instruction::Append),
    ))
    .delimited_by(just('['), just(']'))
    .padded()
    .repeated()
    .collect()
}

impl Instruction<'_> {
    fn eval(&self, number: u64) -> u64 {
        match self {
            Instruction::Append(x) => format!("{number}{x}").parse().unwrap(),
            Instruction::Mul(x) => number * x,
            Instruction::Div(x) => number / x,
            Instruction::Replace(x, y) => number.to_string().replace(x, y).parse::<u64>().unwrap(),
            Instruction::Octal => format!("{number:o}").parse().unwrap(),
            Instruction::Bksp => number / 10,
        }
    }

    fn eval_bounded(&self, number: u64) -> u64 {
        let res = self.eval(number);
        if res > 9999 { number } else { res }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let instructions = parser().parse(input).unwrap();
    let res = (0..=3)
        .flat_map(|press_count| {
            repeat_n(instructions.iter(), press_count).multi_cartesian_product()
        })
        .map(|v| v.into_iter().fold(0, |v, instr| instr.eval(v)))
        .unique()
        .sum();

    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Let's look at how many ways there are to create numbers instead of
    // evaluating them all and removing duplicates.
    //
    // So we start at [0] and go through the instructions, if we haven't seen
    // that number before we add it to a list of new starting positions that we
    // have to check.
    let instructions = parser().parse(input).unwrap();
    let mut seen_numbers = HashSet::new();
    let mut starting_positions = vec![0];
    seen_numbers.insert(0);
    while let Some(pos) = starting_positions.pop() {
        for instruction in &instructions {
            let res = instruction.eval_bounded(pos);
            // if insertion was successful, we have a new starting position.
            if seen_numbers.insert(res) {
                starting_positions.push(res);
            }
        }
    }

    Some(seen_numbers.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
