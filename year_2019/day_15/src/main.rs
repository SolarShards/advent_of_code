use std::collections::HashSet;
use std::{env, fs};
use std::path::PathBuf;

use tokio::runtime::Builder;
use intcode::Computer;

struct Droid {
    remote: Computer,
    position: (i32, i32)
}

impl Droid {

    fn new(program: &str) -> Droid {
        let remote = Computer::new();
        remote.load_program(&program);
        let _ = remote.run_async();
        Droid { remote, position: (0, 0) }
    }

    

    fn next_cell(position: (i32, i32), direction: i64) -> (i32, i32) {
        match direction {
            1 => (position.0, position.1 - 1),
            2 => (position.0, position.1 + 1),
            3 => (position.0 - 1, position.1),
            4 => (position.0 + 1, position.1),
            _ => panic!("Wrong direction command given")
        }
    }

    fn front_and_sides(direction: i64) -> [i64; 3] {
        match direction {
            1 => [1, 3, 4],
            2 => [2, 4, 3],
            3 => [3, 2, 1],
            4 => [4, 1, 2],
            _ => panic!("Wrong direction command given")
        }
    }

    fn back(direction: i64) -> i64 {
        match direction {
            1 => 2,
            2 => 1,
            3 => 4,
            4 => 3,
            _ => panic!("Wrong direction command given")
        }
    }

    async fn explore_maze(&mut self) -> usize {
        let mut visited: HashSet<(i32, i32)> = HashSet::from([self.position]);
        let mut path: Vec<((i32, i32), i64)> = Vec::new();
        let mut target: usize = 0;

        'mainloop: for i in 1..=4 {
            let cell = Droid::next_cell((0,0),i);
            if visited.contains(&cell) {
                continue;
            }
            self.remote.input_async(i).await.unwrap();
            if self.remote.output_async().await.unwrap() > 0 {
                path.push((cell, i));
                visited.insert(cell);
            }
            else {
                continue;
            }

            'bfs: while let Some(&(pos, dir)) = path.last() {
                for direction in Droid::front_and_sides(dir) {
                    let cell = Droid::next_cell(pos, direction);
                    if visited.contains(&cell) {
                        continue;
                    }
                    self.remote.input_async(direction).await.unwrap();
                    match self.remote.output_async().await.unwrap() {
                        0 => (),
                        1 => {
                            self.position = cell;
                            path.push((cell, direction));
                            target = target.max(path.len());
                            visited.insert(cell);
                            continue 'bfs;
                        },
                        2 => {
                            self.position = cell;
                            target = path.len() + 1;
                            break 'mainloop;
                        },
                        _ => panic!("Wrong output received")
                    }
                }

                self.remote.input_async(Droid::back(dir)).await.unwrap();
                self.remote.output_async().await.unwrap();
                if let Some((pos, _)) = path.pop() {
                    self.position = pos;
                }
            }
        }

        target
    }
    
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> usize {
    Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let mut droid = Droid::new(&program);
            droid.explore_maze().await
        })
}

fn part_two(program: String) -> usize {
    Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let mut droid = Droid::new(&program);
            droid.explore_maze().await;
            droid.explore_maze().await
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