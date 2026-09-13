use std::{env, fs};
use std::path::PathBuf;

use itertools::Itertools;
use tokio::runtime::Builder;

use intcode::Computer;


fn tune_open_loop(program: String) -> (i64, [i64; 5]) {
    (0..5)
        .permutations(5)
        .map(|phases| {
            let phase_settings: [i64; 5] = phases.try_into().unwrap();
            let mut signal = 0;
            let amplifier = Computer::new();
            phase_settings
                .iter()
                .for_each(|&phase| {
                    amplifier.load_program(&program);
                    amplifier.input(phase);
                    amplifier.input(signal);
                    amplifier.run().unwrap();
                    signal = amplifier.output().unwrap();
                });
            (signal, phase_settings)
        })
        .max_by_key(|&(s, _)| s)
        .unwrap()

}

async fn tune_closed_loop(program: String) -> (i64, [i64; 5]) {
    let mut best = (i64::MIN, [0; 5]);

    for phases in (5..10).permutations(5) {
        let phase_settings: [i64; 5] = phases.try_into().unwrap();
        let mut amplifiers = [
            Computer::new(),
            Computer::new(),
            Computer::new(),
            Computer::new(),
            Computer::new(),
        ];
        let loop_status = phase_settings
            .iter()
            .zip(amplifiers.iter_mut())
            .map(|(&phase, amplifier)| {
                amplifier.load_program(&program);
                amplifier.input(phase);
                amplifier.run_async()
            })
            .last()
            .unwrap();

        let mut signal = 0;
        while !loop_status.is_finished() {
            amplifiers[0].input_async(signal).await;
            for i in 0..4 {
                let s = amplifiers[i].output_async().await.unwrap();
                amplifiers[i+1].input_async(s).await;
            }
            signal = amplifiers[4].output_async().await.unwrap();
        }

        if signal > best.0 {
            best = (signal, phase_settings);
        }
    }

    best
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

fn part_one(program: String) -> i64 {
    tune_open_loop(program).0
}

fn part_two(program: String) -> i64 {
    Builder::new_current_thread().build().unwrap().block_on(tune_closed_loop(program)).0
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

    #[test]
    fn compute_open_loop_1() {
        let (signal, settings) = tune_open_loop(
            String::from("3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0")
        );
        assert_eq!(signal, 43210);
        assert_eq!(settings, [4,3,2,1,0]);
    }

    #[test]
    fn compute_open_loop_2() {
        let (signal, settings) = tune_open_loop(
            String::from("3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0")
        );
        assert_eq!(signal, 54321);
        assert_eq!(settings, [0,1,2,3,4]);
    }

    #[test]
    fn compute_open_loop_3() {
        let (signal, settings) = tune_open_loop(
            String::from("3,31,3,32,1002,32,10,32,1001,31,-2,31,1007,31,0,33,1002,33,7,33,1,33,31,31,1,32,31,31,4,31,99,0,0,0")
        );
        assert_eq!(signal, 65210);
        assert_eq!(settings, [1,0,4,3,2]);
    }

    #[tokio::test]
    async fn compute_closed_loop_1() {
        let (signal, settings) = tune_closed_loop(
            String::from("3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5")
        ).await;
        assert_eq!(signal, 139629729);
        assert_eq!(settings, [9,8,7,6,5]);
    }

    #[tokio::test]
    async fn compute_closed_loop_2() {
        let (signal, settings) = tune_closed_loop(
            String::from("3,52,1001,52,-5,52,3,53,1,52,56,54,1007,54,5,55,1005,55,26,1001,54,-5,54,1105,1,12,1,53,54,53,1008,54,0,55,1001,55,1,55,2,53,55,53,4,53,1001,56,-1,56,1005,56,6,99,0,0,0,0,10")
        ).await;
        assert_eq!(signal, 18216);
        assert_eq!(settings, [9,7,8,5,6]);
    }
}