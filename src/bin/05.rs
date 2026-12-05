use std::{collections::HashSet, str::FromStr};

use itertools::{Itertools, repeat_n};

advent_of_code::solution!(5);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Octal,
    Bksp,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inside = s
            .strip_prefix("[")
            .ok_or("No [")?
            .strip_suffix("]")
            .ok_or("No ]")?;
        if let Ok(n) = inside.parse() {
            return Ok(Self::Append(n));
        }
        match inside {
            "bksp" => {
                return Ok(Self::Bksp);
            }
            "oct" => {
                return Ok(Self::Octal);
            }
            _ => (),
        }
        if let Some((a, b)) = inside.split_once("->") {
            return Ok(Self::Replace(a.to_string(), b.to_string()));
        }
        let (op, num) = inside.split_at(1);
        let num = num.parse().map_err(|_| "Not number")?;
        match op {
            "*" => Ok(Self::Mul(num)),
            "/" => Ok(Self::Div(num)),
            _ => Err(format!("Could not find a match for {}", s)),
        }
    }
}

fn parse_instructions(input: &str) -> Result<Vec<Instruction>, String> {
    input
        .split_whitespace()
        .map(Instruction::from_str)
        .collect::<Result<_, _>>()
}

impl Instruction {
    fn eval(&self, number: u64) -> u64 {
        match self {
            Instruction::Append(x) => number * 10 + x,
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
    let instructions = parse_instructions(input).unwrap();
    let mut unique_results = HashSet::new();
    for instruction_count in 0..=3 {
        let v = repeat_n(instructions.iter(), instruction_count)
            .multi_cartesian_product()
            .map(|v| v.iter().fold(0, |v, instr| instr.eval(v)));
        unique_results.extend(v);
    }

    Some(unique_results.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    // Let's look at how many ways there are to create numbers instead of
    // evaluating them all and removing duplicates.
    //
    // So we start at [0] and go through the instructions, if we haven't seen
    // that number before we add it to a list of new starting positions that we
    // have to check.
    let instructions = parse_instructions(input).unwrap();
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
