use std::{env, fs};
use std::path::PathBuf;

use intcode::Computer;

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> i64 {
    let computer = Computer::new();
    computer.load_program(&program);
    computer.input(1);
    computer.run().unwrap();
    let mut out = Vec::new();
    while let Some(x) = computer.output() {
        out.push(x);
    }
    assert_eq!(out.len(), 1, "BOOST output -> {out:?}");
    out[0]
}

fn part_two(program: String) -> i64 {
    let computer = Computer::new();
    computer.load_program(&program);
    computer.input(2);
    computer.run().unwrap();
    computer.output().unwrap()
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
