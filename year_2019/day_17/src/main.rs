use std::collections::HashSet;
use std::{env, fs};
use std::path::PathBuf;

use tokio::runtime::Builder;
use intcode::Computer;

fn map_scaffolds(program: String) -> HashSet<(i32, i32)> {
    Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let computer = Computer::new();
            computer.load_program(&program);
            let _ = computer.run_async();

            let mut scaffolds: HashSet<(i32, i32)> = HashSet::new();
            let mut x = 0;
            let mut y = 0;
            while let Some(c) = computer.output_async().await {
                match c as u8 {
                    b'#' => {
                        scaffolds.insert((x, y));
                        x += 1;
                    },
                    b'\n' => {
                        x = 0;
                        y += 1;
                    },
                    _ => x += 1
                }
            }
            
            scaffolds
        })
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> i32 {
    let scaffolds = map_scaffolds(program);
    scaffolds
        .iter()
        .filter_map(|(x, y)| {
            if scaffolds.contains(&(*x+1, *y))
                && scaffolds.contains(&(*x-1, *y))
                && scaffolds.contains(&(*x, *y+1))
                && scaffolds.contains(&(*x, *y-1)) {
                    Some(*x * *y)
                }
            else {
                None
            }
        })
        .sum()
}

fn part_two(program: String) -> usize {
    let scaffolds = map_scaffolds(program);
    0
}

fn main() {
    let part = 1;//env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let input = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(input))
    } else {
        println!("{}", part_two(input))
    }
}