use std::{env, fs};
use std::path::PathBuf;

use tokio::runtime::Builder;
use intcode::Computer;

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> u32 {
    Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let mut blocks = 0;
            let mut cycle = 0;

            let cabinet = Computer::new();
            cabinet.load_program(&program);
            let _ = cabinet.run_async();

            while let Some(x) = cabinet.output_async().await {
                cycle = (cycle + 1) % 3;
                if cycle == 0 && x == 2 {
                    blocks += 1;
                }
            }
            
            blocks
        })
}

fn part_two(program: String) -> i64 {
    Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let mut cycle = 0;

            let cabinet = Computer::new();
            cabinet.load_program(&program);
            cabinet.write(0, 2).unwrap();
            cabinet.run_async().unwrap();

            let mut x: i64 = 0;
            let mut y: i64 = 0;
            let mut tile_x: i64 = -1;
            let mut score: i64 = 0;

            while let Some(n) = cabinet.output_async().await {
                match cycle {
                    0 => x = n,
                    1 => y = n,
                    2 => {
                        match n {
                            3 => tile_x = x,
                            4 => cabinet.input((x - tile_x).clamp(-1, 1)).unwrap(),
                            s => if x == -1 && y == 0 {
                                score = s;
                            }
                        }
                    },
                    _ => ()
                }
                cycle = (cycle + 1) % 3;
            }

            score
        })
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