use std::env;
use std::path::PathBuf;
use std::fs::File;
use std::io::{self, BufRead};

fn read_input(filename: &str) -> Vec<u32> {
    let file = File::open(filename)
        .expect("Failed to read the file {filename}");
    let reader = io::BufReader::new(file);

    reader.lines()
        .map(|line| line.unwrap().parse::<u32>().unwrap())
        .collect()
}

pub fn part_one(input: Vec<u32>) -> u32 {
    input.iter().map(|&m| m / 3 - 2).sum()
}

pub fn part_two(input: Vec<u32>) -> u32 {
    input.iter().map(|&m| {
        let mut fuel = m / 3 - 2;
        let mut sup = fuel;
        while let Some(f) = (sup / 3).checked_sub(2) {
            fuel += f;
            sup = f;
        }
        fuel
    }).sum()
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

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec![12]), 2);
        assert_eq!(part_one(vec![14]), 2);
        assert_eq!(part_one(vec![1969]), 654);
        assert_eq!(part_one(vec![100756]), 33583);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec![14]), 2);
        assert_eq!(part_two(vec![1969]), 966);
        assert_eq!(part_two(vec![100756]), 50346);
    }
}