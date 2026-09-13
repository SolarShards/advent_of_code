use std::{env, fs};
use std::path::PathBuf;
use std::ops::RangeInclusive;

use itertools::Itertools;

pub fn meets_simple_criteria(n: u32) -> bool {
    let digits = n.to_string();
    if !digits.chars().is_sorted() {
        return false;
    }
    for (a, b) in digits.chars().tuple_windows() {
        if a == b {
            return true;
        }
    }
    false
}

pub fn meets_extended_criteria(n: u32) -> bool {
    let mut digits = n.to_string();
    if !digits.chars().is_sorted() {
        return false;
    }
    digits.insert_str(0, " ");
    digits.push_str(" ");
    for (a, b, c, d) in digits.chars().tuple_windows() {
        if a != b && b == c && c != d {
            return true;
        }
    }
    false
}

fn read_input(filename: &str) -> RangeInclusive<u32> {
    let input = fs::read_to_string(filename).unwrap();
    let [start, end] = input
        .trim()
        .split('-')
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>()[..2]
    else {
        panic!()
    };
    start..=end
}

fn part_one(range: RangeInclusive<u32>) -> usize {
    range.filter(|&n| meets_simple_criteria(n)).count()
}

fn part_two(range: RangeInclusive<u32>) -> usize {
    range.filter(|&n| meets_extended_criteria(n)).count()
}

fn main() {
    let part = env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let range = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(range))
    } else {
        println!("{}", part_two(range))
    }
}

#[cfg(test)]
mod tests {
    use super::{meets_simple_criteria, meets_extended_criteria};

    #[test]
    fn test_simple_criteria() {
        assert!(meets_simple_criteria(122345));
        assert!(meets_simple_criteria(111123));
        assert!(!meets_simple_criteria(135679));
        assert!(meets_simple_criteria(111111));
        assert!(!meets_simple_criteria(223450));
        assert!(!meets_simple_criteria(123789));
    }

    #[test]
    fn test_extended_criteria() {
        assert!(meets_extended_criteria(112233));
        assert!(!meets_extended_criteria(123444));
        assert!(meets_extended_criteria(111122));
    }
}