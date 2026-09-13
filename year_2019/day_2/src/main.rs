use std::{env, fs};
use std::path::PathBuf;
use itertools::Itertools;

use intcode::Computer;

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(intcode: String) -> i64 {
    let computer = Computer::new();
    computer.load_program(&intcode);

    let _ =computer.write(1, 12);
    let _ =computer.write(2, 02);
    
    let _ =computer.run();
    computer.read(0).unwrap()
}

fn part_two(intcode: String) -> i64 {
    let computer = Computer::new();
    computer.load_program(&intcode);

    for [noun, verb] in (0..=99).array_combinations_with_replacement::<2>() {
        let computer = computer.clone();

        let _ = computer.write(1, noun);
        let _ = computer.write(2, verb);
        let _ = computer.run();
        if let Some(19690720) = computer.read(0) {
            return 100 * noun + verb;
        }
    }

    panic!("Could not find the noun and verb.");
}

fn main() {
    let part = env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let input = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(input))
    } else {
        println!("{}", part_two(input))
    }
}


// Not test here, they are in the intcode crate.
