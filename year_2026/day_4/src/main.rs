use std::{env, fs};
use std::path::PathBuf;

use std::collections::HashSet;

fn find_shortest_sequence(barcode: &str) -> u32 {
    if barcode.chars().all(|c| c == '?') {
        return 1u32;
    }
    
    'length_trial: for len in 1..=barcode.len() {
        let mut pattern = vec!['?'; len];

        let barcode = barcode
            .chars()
            .collect::<Vec<char>>();
        let groups = barcode.chunks(len);

        for i in 0..len {
            let known = groups
                .clone()
                .filter_map(|group| {
                    if let Some(&c) = group.get(i) {
                        if c != '?' {
                            Some(c)
                        }
                        else {
                            None
                        }
                    }
                    else {
                        None
                    }
                })
                .collect::<HashSet<char>>();

            match known.len() {
                0 => pattern[i] = 'X',
                1 => pattern[i] = *known.iter().next().unwrap(),
                _ => continue 'length_trial
            }
        }

        return len as u32;
    }
    panic!("Could not find a pattern for barcode {barcode}")
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

pub fn part_one(input: &str) -> u32 {
    input
        .lines()
        .map(|barcode| find_shortest_sequence(barcode))
        .sum()
}

pub fn part_two(input: &str) -> u32 {
    find_shortest_sequence(&input.replace('\n', ""))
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

    const SAMPLE_1: &str = "rgbrgbrgbr\n\
                            ?rv\n\
                            o??v???y\n\
                            ??bg?v??\n\
                            ??b?????\n\
                            ???\n";

    const SAMPLE_2: &str = "rro??\n\
                            ?g\n\
                            ?g???\n\
                            ??r?????\n\
                            ??g?\n\
                            ??\n\
                            yy?v?o\n\
                            ???v\n\
                            b?g??\n\
                            ?y??v?or\n\
                            ????r?o\n\
                            ??\n\
                            ?????\n\
                            ?r??v?r\n";


    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE_1), 16);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE_2), 16);
    }
}