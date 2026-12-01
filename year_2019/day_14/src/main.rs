use std::{env, fs};
use std::path::PathBuf;

use std::collections::HashMap;

use regex::Regex;

struct Reaction {
    quantity: u64,
    inputs: HashMap<String, u64>
}

fn parse_recipe(recipe: &str) -> HashMap<String, Reaction> {
    let mut ret = HashMap::new();
    let re = Regex::new(r"(-?\d+) (\w+)").unwrap();
    
    recipe
        .lines()
        .for_each(|reaction| {
            let mut elements = re
                .captures_iter(reaction)
                .map(|cap| {
                    let [quantity, material] = cap.extract().1;
                    (String::from(material), quantity.parse::<u64>().unwrap())
                })
                .collect::<Vec<(String, u64)>>();
            let (output, quantity) = elements.pop().unwrap();
            let inputs = elements.into_iter().collect();
            ret.insert(output, Reaction { quantity, inputs });
        });

    ret
}

fn compute_requirements(recipe: &HashMap<String, Reaction>, nb_fuel: u64) -> HashMap<String, u64> {
    let mut requirements: HashMap<String, u64> = recipe.get("FUEL").unwrap().inputs.clone();
    requirements
        .iter_mut()
        .for_each(|(_, v)| *v *= nb_fuel);

    let mut to_process: HashMap<String, u64> = requirements.clone();
    let mut remaining: HashMap<String, u64> = HashMap::new();

    while !to_process.is_empty() {
        let mut next: HashMap<String, u64> = HashMap::new();
        to_process
            .iter()
            .for_each(|(element, &needed)| {

                let rem = remaining.entry(element.clone()).or_insert(0);

                if *rem >= needed {
                    *rem -= needed;
                }
                else {
                    let needed = needed - *rem;

                    if let Some(reaction) = recipe.get(element) {
                        let nb_reacts = (needed as f64 / reaction.quantity as f64).ceil() as u64;
                        *rem = nb_reacts * reaction.quantity - needed;

                        reaction.inputs
                            .iter()
                            .for_each(|(input, qty)| {
                                next
                                    .entry(input.clone())
                                    .and_modify(|v| *v += qty * nb_reacts)
                                    .or_insert(qty * nb_reacts);
                            });
                    }
                }
            });
            next
                .iter()
                .for_each(|(element, &needed)| {
                    requirements
                                .entry(element.clone())
                                .and_modify(|v| *v += needed)
                                .or_insert(needed);
                });
        to_process = next;
    }
    requirements
}

fn read_input(filename: &str) -> HashMap<String, Reaction> {
    let input = fs::read_to_string(filename).unwrap();
    parse_recipe(&input)
}

fn part_one(recipe: HashMap<String, Reaction>) -> u64 {
    *compute_requirements(&recipe, 1).get("ORE").unwrap()
}

fn part_two(recipe: HashMap<String, Reaction>) -> u64 {
    let mut ore: u64;
    let ore_per_fuel = *compute_requirements(&recipe, 1).get("ORE").unwrap();
    let mut fuel = 1_000_000_000_000 / ore_per_fuel;

    loop {
        ore = *compute_requirements(&recipe, fuel).get("ORE").unwrap();
        let new_fuel = (fuel as f64 * (1_000_000_000_000.0 / ore as f64)) as u64;
        if ore >= 1_000_000_000_000 || new_fuel == fuel {
            return fuel;
        }
        fuel = new_fuel;
    }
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
    
    fn sample_1() -> HashMap<String, Reaction> {
        parse_recipe("\
            10 ORE => 10 A
            1 ORE => 1 B
            7 A, 1 B => 1 C
            7 A, 1 C => 1 D
            7 A, 1 D => 1 E
            7 A, 1 E => 1 FUEL\
        ")
    }
    
    fn sample_2() -> HashMap<String, Reaction> {
        parse_recipe("\
            9 ORE => 2 A
            8 ORE => 3 B
            7 ORE => 5 C
            3 A, 4 B => 1 AB
            5 B, 7 C => 1 BC
            4 C, 1 A => 1 CA
            2 AB, 3 BC, 4 CA => 1 FUEL\
        ")
    }
    
    fn sample_3() -> HashMap<String, Reaction> {
        parse_recipe("\
            157 ORE => 5 NZVS
            165 ORE => 6 DCFZ
            44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL
            12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ
            179 ORE => 7 PSHF
            177 ORE => 5 HKGWZ
            7 DCFZ, 7 PSHF => 2 XJWVT
            165 ORE => 2 GPVTF
            3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT\
        ")
    }

    
    fn sample_4() -> HashMap<String, Reaction> {
        parse_recipe("\
            2 VPVL, 7 FWMGM, 2 CXFTF, 11 MNCFX => 1 STKFG
            17 NVRVD, 3 JNWZP => 8 VPVL
            53 STKFG, 6 MNCFX, 46 VJHF, 81 HVMC, 68 CXFTF, 25 GNMV => 1 FUEL
            22 VJHF, 37 MNCFX => 5 FWMGM
            139 ORE => 4 NVRVD
            144 ORE => 7 JNWZP
            5 MNCFX, 7 RFSQX, 2 FWMGM, 2 VPVL, 19 CXFTF => 3 HVMC
            5 VJHF, 7 MNCFX, 9 VPVL, 37 CXFTF => 6 GNMV
            145 ORE => 6 MNCFX
            1 NVRVD => 8 CXFTF
            1 VJHF, 6 MNCFX => 4 RFSQX
            176 ORE => 6 VJHF\
        ")
    }

    
    fn sample_5() -> HashMap<String, Reaction> {
        parse_recipe("\
            171 ORE => 8 CNZTR
            7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL
            114 ORE => 4 BHXH
            14 VRPVC => 6 BMBT
            6 BHXH, 18 KTJDG, 12 WPTQ, 7 PLWSL, 31 FHTLT, 37 ZDVW => 1 FUEL
            6 WPTQ, 2 BMBT, 8 ZLQW, 18 KTJDG, 1 XMNCP, 6 MZWV, 1 RJRHP => 6 FHTLT
            15 XDBXC, 2 LTCX, 1 VRPVC => 6 ZLQW
            13 WPTQ, 10 LTCX, 3 RJRHP, 14 XMNCP, 2 MZWV, 1 ZLQW => 1 ZDVW
            5 BMBT => 4 WPTQ
            189 ORE => 9 KTJDG
            1 MZWV, 17 XDBXC, 3 XCVML => 2 XMNCP
            12 VRPVC, 27 CNZTR => 2 XDBXC
            15 KTJDG, 12 BHXH => 5 XCVML
            3 BHXH, 2 VRPVC => 7 MZWV
            121 ORE => 7 VRPVC
            7 XCVML => 6 RJRHP
            5 BHXH, 4 VRPVC => 5 LTCX\
        ")
    }

    #[test]
    fn optimize_fuel_production() {
        assert_eq!(part_one(sample_1()), 31);
        assert_eq!(part_one(sample_2()), 165);
        assert_eq!(part_one(sample_3()), 13312);
        assert_eq!(part_one(sample_4()), 180697);
        assert_eq!(part_one(sample_5()), 2210736);
    }

    #[test]
    fn consume_one_trillion_ore() {
        assert_eq!(part_two(sample_3()), 82892753);
        assert_eq!(part_two(sample_4()), 5586022);
        assert_eq!(part_two(sample_5()), 460664);
    }
}