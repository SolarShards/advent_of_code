use std::{env, fs};
use std::path::PathBuf;

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

pub fn part_one(input: &str) -> u32 {
    let map: HashMap<u32, HashSet<u32>> = input
        .lines()
        .enumerate()
        .map(|(idx, line)| {
            (
                idx as u32, 
                line
                    .chars()
                    .enumerate()
                    .filter_map(|(idx, c)| {
                        if c == '#' {
                            Some(idx as u32)
                        }
                        else {
                            None
                        }
                    })
                    .collect()
            )
        })
        .collect();

    map
        .iter()
        .map(|(row, trees)| {
            trees
                .iter()
                .array_combinations::<2>()
                .filter(|&[a, b]| {
                    let bottom_idx = row + a.abs_diff(*b);
                    if let Some(bottom_row) = map.get(&bottom_idx) {
                        bottom_row.contains(a) && bottom_row.contains(b)
                    }
                    else {
                        false
                    }
                })
                .count() as u32
        })
        .sum()
}

pub fn part_two(input: &str) -> u32 {
    let map: HashSet<(i32, i32)> = input
        .lines()
        .enumerate()
        .map(|(y, line)| {
            line
                .chars()
                .enumerate()
                .filter_map(|(x, c)| {
                    if c == '#' {
                        Some((x as i32, y as i32))
                    }
                    else {
                        None
                    }
                })
                .collect::<HashSet<(i32, i32)>>()
        })
        .concat();

    map
        .iter()
        .array_combinations::<2>()
        .filter(|[(ax, ay), (bx, by)]| {
            if (ax == bx) || (ay == by) {
                return false;
            }

            let dx = ax.abs_diff(*bx) as i32;
            let dy = if ax < bx { by - ay } else { ay - by };
            let c = (bx - dy, by + dx);
            let d = (ax - dy, ay + dx);

            map.contains(&c) && map.contains(&d)
        })
        .count() as u32 / 2 + part_one(input)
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

    

    const SAMPLE_1: &str = "#...#\n\
                            .....\n\
                            .....\n\
                            .....\n\
                            #...#\n";

    const SAMPLE_2: &str = ".#..#\n\
                            .....\n\
                            .....\n\
                            .#..#\n\
                            .....\n";

    const SAMPLE_3: &str = ".....\n\
                            .....\n\
                            .##..\n\
                            .##..\n\
                            .....\n";

    const SAMPLE_4: &str = "#.###\n\
                            .##.#\n\
                            ##.##\n\
                            .#.#.\n\
                            .##.#\n";

    const SAMPLE_5: &str = "#..#\n\
                            .##.\n\
                            .##.\n\
                            #..#\n";

    const SAMPLE_6: &str = "#...#\n\
                            .....\n\
                            ..#.#\n\
                            .....\n\
                            #.#.#\n";

    const SAMPLE_7: &str = "#...#..\n\
                            .......\n\
                            ..#...#\n\
                            .......\n\
                            #...#..\n\
                            .......\n\
                            ..#...#\n";

    const SAMPLE_8: &str = ".##..\n\
                            .##.#\n\
                            .....\n\
                            #.##.\n\
                            ..##.\n";

    const SAMPLE_9: &str = "#.#.#\n\
                            .....\n\
                            #.#.#\n\
                            .....\n\
                            #.#.#\n";

    const SAMPLE_10: &str =    "#####\n\
                                #####\n\
                                #####\n\
                                #####\n\
                                #####\n";

    const SAMPLE_11: &str =    ".#...\n\
                                ....#\n\
                                .....\n\
                                #....\n\
                                ...#.\n";

    const SAMPLE_12: &str =    "..#..\n\
                                .....\n\
                                #...#\n\
                                .....\n\
                                ..#..\n";

    const SAMPLE_13: &str =    "....#..\n\
                                .......\n\
                                #......\n\
                                .......\n\
                                ......#\n\
                                .......\n\
                                ..#....\n";

    const SAMPLE_14: &str =    "#..#..#\n\
                                .......\n\
                                .......\n\
                                #..#..#\n\
                                .......\n\
                                .......\n\
                                #..#..#\n";

    const SAMPLE_15: &str =    "..#....\n\
                                ....#..\n\
                                .#....#\n\
                                ...#...\n\
                                #....#.\n\
                                ..#....\n\
                                ....#..\n";

    const SAMPLE_16: &str =    "#.###\n\
                                .##.#\n\
                                ##.##\n\
                                .#.#.\n\
                                .##.#\n";

    const SAMPLE_17: &str =    "#######\n\
                                #######\n\
                                #######\n\
                                #######\n\
                                #######\n\
                                #######\n\
                                #######\n";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE_1), 1);
        assert_eq!(part_one(SAMPLE_2), 1);
        assert_eq!(part_one(SAMPLE_3), 1);
        assert_eq!(part_one(SAMPLE_4), 1);
        assert_eq!(part_one(SAMPLE_5), 2);
        assert_eq!(part_one(SAMPLE_6), 2);
        assert_eq!(part_one(SAMPLE_7), 2);
        assert_eq!(part_one(SAMPLE_8), 2);
        assert_eq!(part_one(SAMPLE_9), 5);
        assert_eq!(part_one(SAMPLE_10), 30);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE_1), 1);
        assert_eq!(part_two(SAMPLE_11), 1);
        assert_eq!(part_two(SAMPLE_12), 1);
        assert_eq!(part_two(SAMPLE_13), 1);
        assert_eq!(part_two(SAMPLE_14), 6);
        assert_eq!(part_two(SAMPLE_15), 6);
        assert_eq!(part_two(SAMPLE_16), 5);
        assert_eq!(part_two(SAMPLE_17), 196);
    }
}