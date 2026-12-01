use std::{env, fs};
use std::path::PathBuf;
use std::ptr;

use regex::Regex;
use num_integer::lcm;

#[derive(Debug, PartialEq, Clone)]
struct Moon {
    x: i32,
    y: i32,
    z: i32,
    vx: i32,
    vy: i32,
    vz: i32
}

impl Moon {
    fn new(x: i32, y: i32, z: i32) -> Moon {
        Moon { x, y, z, vx: 0, vy: 0, vz: 0 }
    }

    fn compute_gravity<'a>(&self, others: impl Iterator<Item = &'a Moon>) -> (i32, i32, i32) {
        let mut g = (0, 0, 0);
        others
            .for_each(|m| {
                [(self.x, m.x, &mut g.0), (self.y, m.y, &mut g.1), (self.z, m.z, &mut g.2)]
                    .iter_mut()
                    .for_each(|(s, o, g)| {
                        match s.cmp(&o) {
                            std::cmp::Ordering::Less => **g += 1,
                            std::cmp::Ordering::Equal => (),
                            std::cmp::Ordering::Greater => **g -= 1,
                        }
                    });
            });
        g
    }

    fn apply_velocity(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        self.z += self.vz;
    }

    fn apply_acceleration(&mut self, ax: i32, ay: i32, az: i32) {
        self.vx += ax;
        self.vy += ay;
        self.vz += az;
    }

    fn potential_energy(&self) -> i32 {
        self.x.abs() + self.y.abs() + self.z.abs()
    }

    fn kinetic_energy(&self) -> i32 {
        self.vx.abs() + self.vy.abs() + self.vz.abs()
    }
}

fn step(moons: &mut [Moon; 4]) {
    (0..4)
        .for_each(|i| {
            let others = moons
                .iter()
                .filter(|&o| !ptr::eq(&moons[i], o));
            let (ax, ay, az) = moons[i].compute_gravity(others);
            moons[i].apply_acceleration(ax, ay, az);
        });

    moons
        .iter_mut()
        .for_each(|m| {
            m.apply_velocity();
        });
}

fn read_input(filename: &str) -> [Moon; 4] {
    let input = fs::read_to_string(filename).unwrap();

    Regex::new(r"<x=(-?\d+), y=(-?\d+), z=(-?\d+)>")
        .unwrap()
        .captures_iter(&input)
        .map(|cap| {
            let [x, y, z] = cap.extract().1.map(|x| x.parse::<i32>().unwrap());
            Moon::new(x, y, z)
        })
        .collect::<Vec<Moon>>()
        .try_into()
        .unwrap()
}

fn part_one(mut moons: [Moon; 4]) -> i32 {
    (0..1000).for_each(|_| step(&mut moons));
    moons
        .iter()
        .map(|m| m.potential_energy() * m.kinetic_energy())
        .sum()
}

fn part_two(mut moons: [Moon; 4]) -> u64 {
    let x_init = [moons[0].x, moons[1].x, moons[2].x, moons[3].x];
    let y_init = [moons[0].y, moons[1].y, moons[2].y, moons[3].y];
    let z_init = [moons[0].z, moons[1].z, moons[2].z, moons[3].z];

    let mut x_cycle: u64 = 0;
    let mut y_cycle: u64 = 0;
    let mut z_cycle: u64 = 0;

    let mut steps: u64 = 0;

    while x_cycle == 0 || y_cycle == 0 || z_cycle == 0 {
        step(&mut moons);
        steps += 1;
        if x_cycle == 0 {
            let values = [moons[0].x, moons[1].x, moons[2].x, moons[3].x];
            if values == x_init {
                x_cycle = steps + 1;
            }
        }
        if y_cycle == 0 {
            let values = [moons[0].y, moons[1].y, moons[2].y, moons[3].y];
            if values == y_init {
                y_cycle = steps + 1;
            }
        }
        if z_cycle == 0 {
            let values = [moons[0].z, moons[1].z, moons[2].z, moons[3].z];
            if values == z_init {
                z_cycle = steps + 1;
            }
        }
    }

    lcm(lcm(x_cycle, y_cycle), z_cycle)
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


#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn text_to_moon_states(text: &str) -> VecDeque<[Moon; 4]> {
        Regex::new(r"pos=<x=\s*(-?\d+), y=\s*(-?\d+), z=\s*(-?\d+)>, vel=<x=\s*(-?\d+), y=\s*(-?\d+), z=\s*(-?\d+)>")
            .unwrap()
            .captures_iter(&text)
            .map(|cap| {
                let [x, y, z, vx, vy, vz] = cap.extract().1.map(|x| x.parse::<i32>().unwrap());
                Moon { x, y, z, vx, vy, vz }
            })
            .collect::<Vec<Moon>>()
            .as_chunks::<4>()
            .0
            .to_vec()
            .into()
    }
    
    fn sample_1() -> VecDeque<[Moon; 4]> {
        text_to_moon_states("
            After 0 steps:
            pos=<x=-1, y=  0, z= 2>, vel=<x= 0, y= 0, z= 0>
            pos=<x= 2, y=-10, z=-7>, vel=<x= 0, y= 0, z= 0>
            pos=<x= 4, y= -8, z= 8>, vel=<x= 0, y= 0, z= 0>
            pos=<x= 3, y=  5, z=-1>, vel=<x= 0, y= 0, z= 0>

            After 1 step:
            pos=<x= 2, y=-1, z= 1>, vel=<x= 3, y=-1, z=-1>
            pos=<x= 3, y=-7, z=-4>, vel=<x= 1, y= 3, z= 3>
            pos=<x= 1, y=-7, z= 5>, vel=<x=-3, y= 1, z=-3>
            pos=<x= 2, y= 2, z= 0>, vel=<x=-1, y=-3, z= 1>

            After 2 steps:
            pos=<x= 5, y=-3, z=-1>, vel=<x= 3, y=-2, z=-2>
            pos=<x= 1, y=-2, z= 2>, vel=<x=-2, y= 5, z= 6>
            pos=<x= 1, y=-4, z=-1>, vel=<x= 0, y= 3, z=-6>
            pos=<x= 1, y=-4, z= 2>, vel=<x=-1, y=-6, z= 2>

            After 3 steps:
            pos=<x= 5, y=-6, z=-1>, vel=<x= 0, y=-3, z= 0>
            pos=<x= 0, y= 0, z= 6>, vel=<x=-1, y= 2, z= 4>
            pos=<x= 2, y= 1, z=-5>, vel=<x= 1, y= 5, z=-4>
            pos=<x= 1, y=-8, z= 2>, vel=<x= 0, y=-4, z= 0>

            After 4 steps:
            pos=<x= 2, y=-8, z= 0>, vel=<x=-3, y=-2, z= 1>
            pos=<x= 2, y= 1, z= 7>, vel=<x= 2, y= 1, z= 1>
            pos=<x= 2, y= 3, z=-6>, vel=<x= 0, y= 2, z=-1>
            pos=<x= 2, y=-9, z= 1>, vel=<x= 1, y=-1, z=-1>

            After 5 steps:
            pos=<x=-1, y=-9, z= 2>, vel=<x=-3, y=-1, z= 2>
            pos=<x= 4, y= 1, z= 5>, vel=<x= 2, y= 0, z=-2>
            pos=<x= 2, y= 2, z=-4>, vel=<x= 0, y=-1, z= 2>
            pos=<x= 3, y=-7, z=-1>, vel=<x= 1, y= 2, z=-2>

            After 6 steps:
            pos=<x=-1, y=-7, z= 3>, vel=<x= 0, y= 2, z= 1>
            pos=<x= 3, y= 0, z= 0>, vel=<x=-1, y=-1, z=-5>
            pos=<x= 3, y=-2, z= 1>, vel=<x= 1, y=-4, z= 5>
            pos=<x= 3, y=-4, z=-2>, vel=<x= 0, y= 3, z=-1>

            After 7 steps:
            pos=<x= 2, y=-2, z= 1>, vel=<x= 3, y= 5, z=-2>
            pos=<x= 1, y=-4, z=-4>, vel=<x=-2, y=-4, z=-4>
            pos=<x= 3, y=-7, z= 5>, vel=<x= 0, y=-5, z= 4>
            pos=<x= 2, y= 0, z= 0>, vel=<x=-1, y= 4, z= 2>

            After 8 steps:
            pos=<x= 5, y= 2, z=-2>, vel=<x= 3, y= 4, z=-3>
            pos=<x= 2, y=-7, z=-5>, vel=<x= 1, y=-3, z=-1>
            pos=<x= 0, y=-9, z= 6>, vel=<x=-3, y=-2, z= 1>
            pos=<x= 1, y= 1, z= 3>, vel=<x=-1, y= 1, z= 3>

            After 9 steps:
            pos=<x= 5, y= 3, z=-4>, vel=<x= 0, y= 1, z=-2>
            pos=<x= 2, y=-9, z=-3>, vel=<x= 0, y=-2, z= 2>
            pos=<x= 0, y=-8, z= 4>, vel=<x= 0, y= 1, z=-2>
            pos=<x= 1, y= 1, z= 5>, vel=<x= 0, y= 0, z= 2>

            After 10 steps:
            pos=<x= 2, y= 1, z=-3>, vel=<x=-3, y=-2, z= 1>
            pos=<x= 1, y=-8, z= 0>, vel=<x=-1, y= 1, z= 3>
            pos=<x= 3, y=-6, z= 1>, vel=<x= 3, y= 2, z=-3>
            pos=<x= 2, y= 0, z= 4>, vel=<x= 1, y=-1, z=-1>
        ")
    }
    
    fn sample_2() -> VecDeque<[Moon; 4]> {
        text_to_moon_states("After 0 steps:
            pos=<x= -8, y=-10, z=  0>, vel=<x=  0, y=  0, z=  0>
            pos=<x=  5, y=  5, z= 10>, vel=<x=  0, y=  0, z=  0>
            pos=<x=  2, y= -7, z=  3>, vel=<x=  0, y=  0, z=  0>
            pos=<x=  9, y= -8, z= -3>, vel=<x=  0, y=  0, z=  0>

            After 10 steps:
            pos=<x= -9, y=-10, z=  1>, vel=<x= -2, y= -2, z= -1>
            pos=<x=  4, y= 10, z=  9>, vel=<x= -3, y=  7, z= -2>
            pos=<x=  8, y=-10, z= -3>, vel=<x=  5, y= -1, z= -2>
            pos=<x=  5, y=-10, z=  3>, vel=<x=  0, y= -4, z=  5>

            After 20 steps:
            pos=<x=-10, y=  3, z= -4>, vel=<x= -5, y=  2, z=  0>
            pos=<x=  5, y=-25, z=  6>, vel=<x=  1, y=  1, z= -4>
            pos=<x= 13, y=  1, z=  1>, vel=<x=  5, y= -2, z=  2>
            pos=<x=  0, y=  1, z=  7>, vel=<x= -1, y= -1, z=  2>

            After 30 steps:
            pos=<x= 15, y= -6, z= -9>, vel=<x= -5, y=  4, z=  0>
            pos=<x= -4, y=-11, z=  3>, vel=<x= -3, y=-10, z=  0>
            pos=<x=  0, y= -1, z= 11>, vel=<x=  7, y=  4, z=  3>
            pos=<x= -3, y= -2, z=  5>, vel=<x=  1, y=  2, z= -3>

            After 40 steps:
            pos=<x= 14, y=-12, z= -4>, vel=<x= 11, y=  3, z=  0>
            pos=<x= -1, y= 18, z=  8>, vel=<x= -5, y=  2, z=  3>
            pos=<x= -5, y=-14, z=  8>, vel=<x=  1, y= -2, z=  0>
            pos=<x=  0, y=-12, z= -2>, vel=<x= -7, y= -3, z= -3>

            After 50 steps:
            pos=<x=-23, y=  4, z=  1>, vel=<x= -7, y= -1, z=  2>
            pos=<x= 20, y=-31, z= 13>, vel=<x=  5, y=  3, z=  4>
            pos=<x= -4, y=  6, z=  1>, vel=<x= -1, y=  1, z= -3>
            pos=<x= 15, y=  1, z= -5>, vel=<x=  3, y= -3, z= -3>

            After 60 steps:
            pos=<x= 36, y=-10, z=  6>, vel=<x=  5, y=  0, z=  3>
            pos=<x=-18, y= 10, z=  9>, vel=<x= -3, y= -7, z=  5>
            pos=<x=  8, y=-12, z= -3>, vel=<x= -2, y=  1, z= -7>
            pos=<x=-18, y= -8, z= -2>, vel=<x=  0, y=  6, z= -1>

            After 70 steps:
            pos=<x=-33, y= -6, z=  5>, vel=<x= -5, y= -4, z=  7>
            pos=<x= 13, y= -9, z=  2>, vel=<x= -2, y= 11, z=  3>
            pos=<x= 11, y= -8, z=  2>, vel=<x=  8, y= -6, z= -7>
            pos=<x= 17, y=  3, z=  1>, vel=<x= -1, y= -1, z= -3>

            After 80 steps:
            pos=<x= 30, y= -8, z=  3>, vel=<x=  3, y=  3, z=  0>
            pos=<x= -2, y= -4, z=  0>, vel=<x=  4, y=-13, z=  2>
            pos=<x=-18, y= -7, z= 15>, vel=<x= -8, y=  2, z= -2>
            pos=<x= -2, y= -1, z= -8>, vel=<x=  1, y=  8, z=  0>

            After 90 steps:
            pos=<x=-25, y= -1, z=  4>, vel=<x=  1, y= -3, z=  4>
            pos=<x=  2, y= -9, z=  0>, vel=<x= -3, y= 13, z= -1>
            pos=<x= 32, y= -8, z= 14>, vel=<x=  5, y= -4, z=  6>
            pos=<x= -1, y= -2, z= -8>, vel=<x= -3, y= -6, z= -9>

            After 100 steps:
            pos=<x=  8, y=-12, z= -9>, vel=<x= -7, y=  3, z=  0>
            pos=<x= 13, y= 16, z= -3>, vel=<x=  3, y=-11, z= -5>
            pos=<x=-29, y=-11, z= -1>, vel=<x= -3, y=  7, z=  4>
            pos=<x= 16, y=-13, z= 23>, vel=<x=  7, y=  1, z=  1>
        ")
    }

    #[test]
    fn test_part_1() {
        [(sample_1(), 1, 179), (sample_2(), 10, 1940)]
            .iter_mut()
            .for_each(|(states, step_mult, expected_energy)| {
                let mut moons = states.pop_front().unwrap();

                (1..=10)
                    .for_each(|i| {
                        (0..*step_mult).for_each(|_| step(&mut moons));
                        assert_eq!(moons, states.pop_front().unwrap(), "Failed at step {i}");
                    });

                let total_energy: i32 = moons
                    .iter()
                    .map(|m| m.potential_energy() * m.kinetic_energy())
                    .sum();

                assert_eq!(total_energy, *expected_energy);
            });       
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_two(sample_1().pop_front().unwrap()), 2772);
        assert_eq!(part_two(sample_2().pop_front().unwrap()), 4686774924);
    }
}