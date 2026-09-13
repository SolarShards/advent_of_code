use std::{env, fs};
use std::path::PathBuf;
use std::collections::HashMap;

fn read_orbits(orbital_map: String) -> HashMap<String, String> {
    orbital_map
        .lines()
        .map(|line| {
            let line = line.trim().split(')').collect::<Vec<&str>>();
            (String::from(line[1]), String::from(line[0]))
        })
        .collect()
}

fn count_orbits(orbital_map: HashMap<String, String>) -> u32 {
    orbital_map
        .iter()
        .map(|(_, o)| {
            let mut object = o;
            let mut orbits = 1u32;

            while let Some(next) = orbital_map.get(object) {
                object = next;
                orbits+= 1;
            }

            orbits
        })
        .sum()
}

fn count_orbital_transfers(orbital_map: HashMap<String, String>, start: &str, end: &str) -> u32 {
    let mut a = orbital_map.get(start).unwrap();
    let mut b = orbital_map.get(end).unwrap();
    let mut path_a: HashMap<String, u32> = HashMap::from([(a.clone(), 0)]);
    let mut path_b: HashMap<String, u32> = HashMap::from([(b.clone(), 0)]);
    let mut a_moves = 0u32;
    let mut b_moves = 0u32;

    loop {
        if let Some(next) = orbital_map.get(a) {
            a_moves += 1;
            if let Some(&n) = path_b.get(next) {
                break a_moves + n;
            }
            a = next;
            path_a.insert(a.clone(), a_moves);
        };

        if let Some(next) = orbital_map.get(b) {
            b_moves += 1;
            if let Some(&n) = path_a.get(next) {
                break b_moves + n;
            }
            b = next;
            path_b.insert(b.clone(), b_moves);
        };
    }
}

fn read_input(filename: &str) -> HashMap<String, String> {
    read_orbits(fs::read_to_string(filename).unwrap())
}

fn part_one(orbital_map: HashMap<String, String>) -> u32 {
    count_orbits(orbital_map)
}

fn part_two(orbital_map: HashMap<String, String>) -> u32 {
    count_orbital_transfers(orbital_map, "YOU", "SAN")
}

fn main() {
    let part = 2;//env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let input = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(input))
    } else {
        println!("{}", part_two(input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_1() -> HashMap<String, String> {
        read_orbits(String::from("COM)B\nB)C\nC)D\nD)E\nE)F\nB)G\nG)H\nD)I\nE)J\nJ)K\nK)L\n"))
    }

    fn sample_2() -> HashMap<String, String> {
        read_orbits(String::from("COM)B\nB)C\nC)D\nD)E\nE)F\nB)G\nG)H\nD)I\nE)J\nJ)K\nK)L\nK)YOU\nI)SAN\n"))
    }

    #[test]
    fn orbits_counting() {
        assert_eq!(count_orbits(sample_1()), 42);
    }

    #[test]
    fn orbital_transfers_counting() {
        assert_eq!(count_orbital_transfers(sample_2(), "YOU", "SAN"), 4);
    }
}
