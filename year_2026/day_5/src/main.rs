use std::{env, fs};
use std::path::PathBuf;

use std::collections::HashSet;

use regex::regex;

enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace
}

impl Instruction {
    fn execute(&self, input: u32) -> u32 {
        let output = match *self {
            Instruction::Append(n) => input * 10 + n,
            Instruction::Multiply(n) => input * n,
            Instruction::Divide(n) => input / n,
            Instruction::Replace(l, r) => input
                .to_string()
                .replace(&l.to_string(), &r.to_string())
                .parse::<u32>()
                .unwrap()
            ,
            Instruction::Octal => format!("{:o}", input)
                .parse::<u32>()
                .unwrap()
            ,
            Instruction::Backspace => input / 10
        };
        if output < 10000 { output } else { input }
    }
}

fn parse_buttons(buttons: &str) -> Vec<Instruction> {
    let mut instruction_set: Vec<Instruction> = Vec::new();

    regex!(r"\[(\d+)\]").captures_iter(&buttons).for_each(|caps| {
            let [n] = caps.extract().1.map(|x| x.parse::<u32>().unwrap());
            instruction_set.push(Instruction::Append(n));
    });

    regex!(r"\[\*(\d+)\]").captures_iter(&buttons).for_each(|caps| {
            let [n] = caps.extract().1.map(|x| x.parse::<u32>().unwrap());
            instruction_set.push(Instruction::Multiply(n));
    });

    regex!(r"\[/(\d+)\]").captures_iter(&buttons).for_each(|caps| {
            let [n] = caps.extract().1.map(|x| x.parse::<u32>().unwrap());
            instruction_set.push(Instruction::Divide(n));
    });

    regex!(r"\[(\d+)->(\d+)\]").captures_iter(&buttons).for_each(|caps| {
            let [from, to] = caps.extract().1.map(|x| x.parse::<u32>().unwrap());
            instruction_set.push(Instruction::Replace(from, to));
    });

    if buttons.contains("[oct]") {
        instruction_set.push(Instruction::Octal);
    }

    if buttons.contains("[bksp]") {
        instruction_set.push(Instruction::Backspace);
    }

    instruction_set
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

pub fn part_one(input: &str) -> u32 {
    let instructions = parse_buttons(input);
    let mut values: HashSet<u32> = HashSet::from([0]);
    (0..3)
        .for_each(|_| {
            let mut new_values: HashSet<u32> = HashSet::new();
            values
                .iter()
                .for_each(|&value| {
                    instructions
                        .iter()
                        .for_each(|instruction| {
                            new_values.insert(instruction.execute(value));
                        });
                });
            values.extend(&new_values);
        });
    values.iter().sum()
}

pub fn part_two(input: &str) -> u32 {
    let instructions = parse_buttons(input);
    let mut values: HashSet<u32> = HashSet::from([0]);
    loop {
        let mut new_values: HashSet<u32> = HashSet::new();
        values
            .iter()
            .for_each(|&value| {
                instructions
                    .iter()
                    .for_each(|instruction| {
                        new_values.insert(instruction.execute(value));
                    });
            });
        if new_values.is_subset(&values) {
            return values.iter().sum();
        }
        values.extend(&new_values);
    }
}

fn main() {
    let part = env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let input = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(&input))
    }
    else {
        println!("{}", part_two(&input))
    }
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 4268);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE), 35332647);
    }
}