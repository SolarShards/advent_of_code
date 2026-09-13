use std::{env, fs};
use std::path::PathBuf;
use std::collections::HashSet;
use std::ops::RangeInclusive;

use itertools::Itertools;
use itertools::EitherOrBoth::{Both, Left, Right};
use itertools::iproduct;

enum Direction {
    Forward,
    Backward
}

pub struct Wire {
    verticals: Vec<(i32, RangeInclusive<i32>, Direction)>,
    horizontals: Vec<(RangeInclusive<i32>, i32, Direction)>
}

impl Wire {

    fn from_string(path: &str) -> Wire {
        let mut pos = (0, 0);
        let mut verticals: Vec<(i32, RangeInclusive<i32>, Direction)> = Vec::new();
        let mut horizontals: Vec<(RangeInclusive<i32>, i32, Direction)> = Vec::new();
        path.trim().split(',').for_each(|line| {
            let direction = line.chars().next().unwrap();
            let steps = line[1..].parse::<i32>().unwrap();
            match direction {
                'R' => {
                    horizontals.push((pos.0..=(pos.0+steps), pos.1, Direction::Forward));
                    pos.0 += steps;
                },
                'U' => {
                    verticals.push((pos.0, (pos.1-steps)..=pos.1, Direction::Backward));
                    pos.1 -= steps;
                },
                'L' => {
                    horizontals.push(((pos.0-steps)..=pos.0, pos.1, Direction::Backward));
                    pos.0 -= steps;
                },
                'D' => {
                    verticals.push((pos.0, pos.1..=(pos.1+steps), Direction::Forward));
                    pos.1 += steps;
                },
                _ => panic!("Failed parsing")
            }
        });

        Wire { verticals, horizontals }
    }

    fn intersect(&self, other: &Wire) -> HashSet<(i32, i32)> {
        let mut intersections: HashSet<(i32, i32)> = HashSet::new();
            [(&self.verticals, &other.horizontals), (&other.verticals, &self.horizontals)]
                .iter()
                .for_each(|(verticals, horizontals)| {
                    let half = iproduct!(*verticals, *horizontals)
                        .filter_map(|(v, h)| {
                            if v.1.contains(&h.1) && h.0.contains(&v.0) {
                                Some((v.0, h.1))
                            }
                            else {
                                None
                            }
                        })
                        .collect::<HashSet<(i32, i32)>>();
                    intersections.extend(half);
                });
            intersections.remove(&(0, 0));
            println!("{intersections:?}");
            intersections
    }

    fn full_path(&self) -> Vec<(i32, i32)> {
        let mut path: Vec<(i32, i32)> = vec![(0, 0)];
        let v = self.verticals
            .iter()
            .map(|(x, y_range, direction)| {
                match direction {
                    Direction::Forward => {
                        y_range.clone().map(|y| (*x, y)).collect::<Vec<(i32, i32)>>()
                    },
                    Direction::Backward => {
                        y_range.clone().rev().map(|y| (*x, y)).collect::<Vec<(i32, i32)>>()
                    }
                }
            })
            .collect::<Vec<Vec<(i32, i32)>>>();

        let h = self.horizontals
            .iter()
            .map(|(x_range, y, direction)| {
                match direction {
                    Direction::Forward => {
                        x_range.clone().map(|x| (x, *y)).collect::<Vec<(i32, i32)>>()
                    },
                    Direction::Backward => {
                        x_range.clone().rev().map(|x| (x, *y)).collect::<Vec<(i32, i32)>>()
                    }
                }
            })
            .collect::<Vec<Vec<(i32, i32)>>>();
        
        let it;
        if v[0][0] == (0, 0) {
            it = v.iter().zip_longest(h);
        }
        else {
            it = h.iter().zip_longest(v);
        }

        it.for_each(|x| {
            match x {
                Both(l, r) => {
                    path.extend(l[1..].iter().copied());
                    path.extend(r[1..].iter().copied());
                },
                Left(l) => path.extend(l[1..].iter().copied()),
                Right(r) => path.extend(r[1..].iter().copied())
            }
        });

        path
    }
}

fn read_input(filename: &str) -> (Wire, Wire) {
    let input = fs::read_to_string(filename).unwrap();
    let (a, b) = input.split_once('\n').unwrap();

    (Wire::from_string(a), Wire::from_string(b))
}

fn part_one(a: Wire, b: Wire) -> i32 {
    a.intersect(&b).iter().map(|&(x, y)| x.abs() + y.abs()).min().unwrap()
}

fn part_two(a: Wire, b: Wire) -> u32 {
    let paths = [a.full_path(), b.full_path()];
    let steps = a.intersect(&b)
        .iter()
        .map(|&point| {
            paths
                .iter()
                .map(|path| {
                    path
                        .iter()
                        .position(|&x| x == point)
                        .unwrap() as u32
                })
                .sum()
        })
        .collect::<Vec<u32>>();
    *steps.iter().min().unwrap()
}

fn main() {
    let part = env::args().nth(1).unwrap().parse::<i32>().unwrap();
    let (a, b) = read_input(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt").to_str().unwrap());
    if part == 1 {
        println!("{}", part_one(a, b))
    } else {
        println!("{}", part_two(a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_1() -> (Wire, Wire) {
        (Wire::from_string("R8,U5,L5,D3"), Wire::from_string("U7,R6,D4,L4"))
    }

    fn sample_2() -> (Wire, Wire) {
        (Wire::from_string("R75,D30,R83,U83,L12,D49,R71,U7,L72"), Wire::from_string("U62,R66,U55,R34,D71,R55,D58,R83"))
    }

    fn sample_3() -> (Wire, Wire) {
        (Wire::from_string("R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51"), Wire::from_string("U98,R91,D20,R16,D67,R40,U7,R15,U6,R7"))
    }

    #[test]
    fn part_1_test_case_1() {
        let (a, b) = sample_1();
        assert_eq!(part_one(a, b), 6);
    }

    #[test]
    fn part_1_test_case_2() {
        let (a, b) = sample_2();
        assert_eq!(part_one(a, b), 159);
    }

    #[test]
    fn part_1_test_case_3() {
        let (a, b) = sample_3();
        assert_eq!(part_one(a, b), 135);
    }

    #[test]
    fn part_2_test_case_1() {
        let (a, b) = sample_1();
        assert_eq!(part_two(a, b), 30);
    }

    #[test]
    fn part_2_test_case_2() {
        let (a, b) = sample_2();
        assert_eq!(part_two(a, b), 610);
    }

    #[test]
    fn part_2_test_case_3() {
        let (a, b) = sample_3();
        assert_eq!(part_two(a, b), 410);
    }
}