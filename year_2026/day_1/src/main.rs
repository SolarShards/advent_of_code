use std::env;
use std::path::PathBuf;
use std::fs::File;
use std::io::{self, BufRead};
use std::collections::HashMap;

fn sort_inventory(inventory: Vec<u32>) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    inventory
        .iter()
        .for_each(|&x| {
            counts
                .entry(x)
                .and_modify(|e| *e += 1)
                .or_insert(1);
        });
    let mut counts = counts
        .into_iter()
        .collect::<Vec<_>>();
    counts.sort_by_key(|&(_, v)| v);
    counts
}

fn read_input(filename: &str) -> Vec<u32> {
    let file = File::open(filename)
        .expect("Failed to read the file {filename}");
    let reader = io::BufReader::new(file);

    reader.lines()
        .map(|line| line.unwrap().parse::<u32>().unwrap())
        .collect()
}

pub fn part_one(input: Vec<u32>) -> u32 {
    let inventory = sort_inventory(input);
    inventory[inventory.len()-3..].iter().map(|&(k, _)| k).product()
}

pub fn part_two(input: Vec<u32>) -> u32 {
    let inventory = sort_inventory(input);
    inventory[..3].iter().map(|&(k, _)| k).product()
}

fn main() {
    let part = env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let input = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(input))
    }
    else {
        println!("{}", part_two(input))
    }
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};
    
    fn sample() -> Vec<u32> {
        vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76]
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(sample()), 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(sample()), 193050);
    }
}