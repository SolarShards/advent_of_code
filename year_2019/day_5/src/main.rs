use std::{env, fs};
use std::path::PathBuf;

use intcode::Computer;

fn run_diagnostic(program: String, system_id: i64) -> i64 {
    let computer = Computer::new();
    computer.load_program(&program);
    computer.input(system_id);
    computer.run().unwrap();
    computer.output().unwrap()
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> i64 {
    run_diagnostic(program, 1)
}

fn part_two(program: String) -> i64 {
    run_diagnostic(program, 5)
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
