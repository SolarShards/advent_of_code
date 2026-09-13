use std::{env, fs};
use std::path::PathBuf;
use std::collections::{HashMap, HashSet};

use num_integer::gcd;

fn parse_map(map: &str) -> HashSet<(i32, i32)> {
    map
        .lines()
        .enumerate()
        .map(|(y, line)| {
            line
                .char_indices()
                .filter_map(|(x, c)| {
                    if c == '#'{ Some((x as i32, y as i32)) }  else { None }
                })
                .collect::<HashSet<(i32, i32)>>()
        })
        .flatten()
        .collect()
}

fn find_best_location(asteroids: &HashSet<(i32, i32)>) -> (i32, (i32, i32)) {
    asteroids
        .iter()
        .map(|&(x0, y0)| {
            let detected = asteroids
                .iter()
                .filter_map(|&(x, y)| {
                    if x == x0 && y == y0 {
                        None
                    }
                    else {
                        let (rx, ry) = (x - x0, y - y0);
                        let factor = gcd(rx, ry);
                        Some((rx / factor, ry / factor))
                    }
                })
                .collect::<HashSet<(i32, i32)>>()
                .len();

            (detected as i32, (x0, y0))
        })
        .max()
        .unwrap()
}

fn vaporize(asteroids: HashSet<(i32, i32)>, stop_after: Option<usize>) -> Vec<(i32, i32)> {
    let mut vaporized = Vec::new();

    let (x0, y0) = find_best_location(&asteroids).1;
    let asteroids = asteroids
        .iter()
        .filter_map(|&(x, y)|
            if x == x0 && y == y0 {None} else { Some((x - x0, y - y0))}
        )
        .collect::<HashSet<(i32, i32)>>();

    let stop_after = stop_after.unwrap_or_else(|| asteroids.len());

    let mut asteroids_by_unit_vector: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();

    asteroids
        .iter()
        .for_each(|&(x, y)| {
            let factor = gcd(x, y);
            let unit_vector = (x / factor, y / factor);
            asteroids_by_unit_vector
                .entry(unit_vector)
                .and_modify(|e| { e.push((x, y)) })
                .or_insert(vec![(x, y)]);
        });

    asteroids_by_unit_vector
        .values_mut()
        .for_each(|v|
            v.sort_by_key(|&(x, y)| -(x.abs() + y.abs()))
        );
    
    let mut unit_vectors = asteroids_by_unit_vector
        .keys()
        .copied()
        .collect::<Vec<(i32, i32)>>();
    unit_vectors.sort_by_key(|&(x, y)| {
        let mut angle = (x as f64).atan2(-y as f64);
        if angle < 0.0 {
            angle += 2.0 * std::f64::consts::PI;
        }
        (angle * 1000.0) as i32
    });

    unit_vectors.iter().for_each(|&(x, y)| {
        let mut angle = (x as f64).atan2(-y as f64);
        if angle < 0.0 {
            angle += 2.0 * std::f64::consts::PI;
        }
    });

    'outer: loop {
        for uv in unit_vectors.iter() {
            if let Some((x, y)) = asteroids_by_unit_vector.get_mut(uv).unwrap().pop() {
                vaporized.push((x + x0, y + y0));
                if vaporized.len() == stop_after {
                    break 'outer;
                }
            }
        }
    }

    vaporized
}

fn read_input(filename: &str) -> HashSet<(i32, i32)> {
    parse_map(&fs::read_to_string(filename).unwrap())
}

fn part_one(map: HashSet<(i32, i32)>) -> i32 {
    find_best_location(&map).0
}

fn part_two(map: HashSet<(i32, i32)>) -> i32 {
    let (x, y) = *vaporize(map, Some(200)).last().unwrap();
    x * 100 + y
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

    const SAMPLE_1: &str = ".#..#\n\
                            .....\n\
                            #####\n\
                            ....#\n\
                            ...##\n";

    const SAMPLE_2: &str = "......#.#.\n\
                            #..#.#....\n\
                            ..#######.\n\
                            .#.#.###..\n\
                            .#..#.....\n\
                            ..#....#.#\n\
                            #..#....#.\n\
                            .##.#..###\n\
                            ##...#..#.\n\
                            .#....####\n";

    const SAMPLE_3: &str = "#.#...#.#.\n\
                            .###....#.\n\
                            .#....#...\n\
                            ##.#.#.#.#\n\
                            ....#.#.#.\n\
                            .##..###.#\n\
                            ..#...##..\n\
                            ..##....##\n\
                            ......#...\n\
                            .####.###.\n";

    const SAMPLE_4: &str = ".#..#..###\n\
                            ####.###.#\n\
                            ....###.#.\n\
                            ..###.##.#\n\
                            ##.##.#.#.\n\
                            ....###..#\n\
                            ..#.#..#.#\n\
                            #..#.#.###\n\
                            .##...##.#\n\
                            .....#.#..\n";

    const SAMPLE_5: &str = ".#..##.###...#######\n\
                            ##.############..##.\n\
                            .#.######.########.#\n\
                            .###.#######.####.#.\n\
                            #####.##.#.##.###.##\n\
                            ..#####..#.#########\n\
                            ####################\n\
                            #.####....###.#.#.##\n\
                            ##.#################\n\
                            #####.##.###..####..\n\
                            ..######..##.#######\n\
                            ####.##.####...##..#\n\
                            .#####..#.######.###\n\
                            ##...#.##########...\n\
                            #.##########.#######\n\
                            .####.#.###.###.#.##\n\
                            ....##.##.###..#####\n\
                            .#.#.###########.###\n\
                            #.#.#.#####.####.###\n\
                            ###.##.####.##.#..##\n";

    #[test]
    fn parsing() {
        assert_eq!(
            parse_map(SAMPLE_1),
            HashSet::from([(1, 0), (4, 0), (3, 2), (4, 3), (2, 2), (3, 4), (4, 4), (4, 2), (1, 2), (0, 2)])
        );
    }

    #[test]
    fn best_location() {
        assert_eq!(find_best_location(&parse_map(SAMPLE_1)), (8, (3, 4)));
        assert_eq!(find_best_location(&parse_map(SAMPLE_2)), (33, (5, 8)));
        assert_eq!(find_best_location(&parse_map(SAMPLE_3)), (35, (1, 2)));
        assert_eq!(find_best_location(&parse_map(SAMPLE_4)), (41, (6, 3)));
        assert_eq!(find_best_location(&parse_map(SAMPLE_5)), (210, (11, 13)));
    }

    #[test]
    fn vaporization() {
        let vaporized = vaporize(parse_map(SAMPLE_5), None);
        assert_eq!(vaporized[0], (11, 12));
        assert_eq!(vaporized[1], (12, 1));
        assert_eq!(vaporized[2], (12, 2));
        assert_eq!(vaporized[9], (12, 8));
        assert_eq!(vaporized[19], (16, 0));
        assert_eq!(vaporized[49], (16, 9));
        assert_eq!(vaporized[99], (10, 16));
        assert_eq!(vaporized[198], (9, 6));
        assert_eq!(vaporized[199], (8, 2));
        assert_eq!(vaporized[200], (10, 9));
        assert_eq!(vaporized[298], (11, 1));
    }
}