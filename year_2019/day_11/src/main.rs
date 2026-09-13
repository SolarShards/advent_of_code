use std::{env, fs};
use std::path::PathBuf;
use std::collections::HashSet;

use intcode::Computer;
use tokio::runtime::Builder;

enum Orientation {
    UP,
    RIGHT,
    DOWN,
    LEFT
}

impl Orientation {
    fn unit_vector(&self) -> (i32, i32) {
        match self {
            Orientation::UP => (0, -1),
            Orientation::RIGHT => (1, 0),
            Orientation::DOWN => (0, 1),
            Orientation::LEFT => (-1, 0)
        }
    }

    fn left(&self) -> Orientation {
        match self {
            Orientation::UP => Orientation::LEFT,
            Orientation::RIGHT => Orientation::UP,
            Orientation::DOWN => Orientation::RIGHT,
            Orientation::LEFT => Orientation::DOWN
        }
    }

    fn right(&self) -> Orientation {
        match self {
            Orientation::UP => Orientation::RIGHT,
            Orientation::RIGHT => Orientation::DOWN,
            Orientation::DOWN => Orientation::LEFT,
            Orientation::LEFT => Orientation::UP
        }
    }
}

struct Robot {
    brain: Computer,
    position: (i32, i32),
    orientation: Orientation,
    white_panels: HashSet<(i32, i32)>
}

impl Robot {
    fn new(program: &str) -> Robot{
        let brain = Computer::new();
        brain.load_program(program);
        Robot { brain, position: (0, 0), orientation: Orientation::UP, white_panels: HashSet::new() }
    }

    fn turn(&mut self, direction: i64) {
        self.orientation = match direction {
            0 => self.orientation.left(),
            1 => self.orientation.right(),
            _ => panic!("Wrong orientation")
        }
    }

    fn move_forward(&mut self) {
        let (x, y) = self.orientation.unit_vector();
        self.position.0 += x;
        self.position.1 += y;
    }

    fn read_camera(&self) -> i64 {
        self.white_panels.contains(&self.position) as i64
    }

    fn paint(&mut self, color: i64) {
        match color {
            0 => { self.white_panels.remove(&self.position); },
            1 => { self.white_panels.insert(self.position); },
            _ => panic!("Wrong color")
        }
    }

    async fn count_painted_panels(&mut self) -> usize {
        let mut count: HashSet<(i32, i32)> = HashSet::new();
        let program_status = self.brain.run_async();
        while !program_status.is_finished() {
            let current_color = self.read_camera();
            self.brain.input_async(current_color).await;
            let chosen_color = self.brain.output_async().await.unwrap();
            if  current_color != chosen_color {
                count.insert(self.position);
            }
            self.paint(chosen_color);
            self.turn(self.brain.output_async().await.unwrap());
            self.move_forward();
        }
        count.len()
    }

    async fn paint_id(&mut self) -> String {
        self.white_panels.insert((0, 0));
        let program_status = self.brain.run_async();
        while !program_status.is_finished() {
            self.brain.input_async(self.read_camera()).await;
            self.paint(self.brain.output_async().await.unwrap());
            self.turn(self.brain.output_async().await.unwrap());
            self.move_forward();
        }

        let x_min = self.white_panels.iter().min_by_key(|(x, _)| *x).unwrap().0;
        let x_max = self.white_panels.iter().max_by_key(|(x, _)| *x).unwrap().0;
        let y_min = self.white_panels.iter().min_by_key(|(_, y)| *y).unwrap().1;
        let y_max = self.white_panels.iter().max_by_key(|(_, y)| *y).unwrap().1;

        let hull: Vec<u8> = (y_min..=y_max)
            .map(|y| {
                (x_min..=x_max)
                    .map(|x| if self.white_panels.contains(&(x, y)) { b'#' } else { b' ' })
                    .collect::<Vec<u8>>()
            })
            .collect::<Vec<_>>()
            .join(&b'\n');
        
        String::from_utf8(hull).unwrap()
    }
}


fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> usize {
    Builder::new_current_thread().build().unwrap().block_on(Robot::new(&program).count_painted_panels())
}

fn part_two(program: String) -> String {
    Builder::new_current_thread().build().unwrap().block_on(Robot::new(&program).paint_id())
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
