use std::{env, fs};
use std::path::PathBuf;

use std::collections::HashMap;

const PATTERN: &str = "roygbv";

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

pub fn part_one(input: &str) -> u32 {
    let pos: HashMap<char, i32> = HashMap::from_iter(
        PATTERN
            .char_indices()
            .map(|(idx, c)| (c, idx as i32))
    );
    let mut distance: u32 = 0;

    let mut program = input
        .chars()
        .collect::<Vec<char>>();

    program.insert(0, 'r');

    program
        .windows(2)
        .for_each(|pair| {
            let [a, b] = pair[..2] else {
                panic!()
            };
            let mut delta = pos[&b] - pos[&a];
            if delta <= 0 {
                delta += 6;
            }
            distance += delta as u32;
        });

    distance
}

pub fn part_two(input: &str) -> u32 {
    let mut distance: u32 = 0;

    let mut colors = PATTERN
        .chars()
        .rev()
        .collect::<Vec<char>>();
    colors.rotate_right(1);

    let mut count : HashMap<char, u32> = HashMap::new();
    input
        .chars()
        .for_each(|c| {
            count
                .entry(c)
                .and_modify(|e| *e += 1)
                .or_insert(1);
        });

    let mut delta: u32 = 6;
    colors
        .iter()
        .for_each(|c|{
            if let Some(&n) = count.get(c) {
                distance += 6 * (n-1) + delta;
                delta = 5;
            }
            else {
                delta -= 1;
            }
        });

    distance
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

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), 16);
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}