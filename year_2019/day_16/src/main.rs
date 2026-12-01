use std::{env, fs};
use std::path::PathBuf;

use ndarray::{Array1, Array2};

const BASE_PATTERN: [i32; 4] = [0, 1, 0, -1];

fn fft(signal: &mut Vec<i32>, phases: u32) {
    let mut s: Array1<i32> = Array1::from_vec(signal.clone());
    let fft_matrix : Array2<i32> = Array2::from_shape_fn(
        (s.len(), s.len()),
        |(row, col)| BASE_PATTERN[((row+1) / (col+1)) %4]);
    
    (0..phases).for_each(|_| {
        s = s.dot(&fft_matrix).map_mut(|x| x.abs() % 10);
    });
    *signal = s.to_vec();
}

fn signal_from_str(input: &str) -> Vec<i32> {
    input.bytes().map(|b| (b - b'0') as i32).collect()
}

fn read_input(filename: &str) -> Vec<i32> {
    let input = fs::read_to_string(filename).unwrap();
    signal_from_str(&input)
}

fn part_one(mut signal: Vec<i32>) -> i32 {
    fft(&mut signal, 100);
    signal[..8]
        .iter()
        .fold(0, |acc, &digit| acc * 10 + digit)
}

fn part_two(signal: Vec<i32>) -> i32 {
    let offset = signal[..7]
        .iter()
        .fold(0, |acc, &digit| acc * 10 + digit);
    assert!(offset >= signal.len() as i32 * 5000, "This method won't work");
    let mut signal = signal.repeat(10000);
    signal.drain(0..offset as usize);
    (0..100)
        .for_each(|_| {
            (1..signal.len()).rev().for_each(|index| {
                signal[index - 1] = (signal[index - 1] + signal[index]) % 10;
            });
        });
    signal[..8]
        .iter()
        .fold(0, |acc, &digit| acc * 10 + digit)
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
    fn part_1() {
        let mut signal = signal_from_str("12345678");
        fft(&mut signal, 1);
        assert_eq!(signal, signal_from_str("48226158"));
        fft(&mut signal, 1);
        assert_eq!(signal, signal_from_str("34040438"));
        fft(&mut signal, 1);
        assert_eq!(signal, signal_from_str("03415518"));
        fft(&mut signal, 1);
        assert_eq!(signal, signal_from_str("01029498"));

        let mut signal = signal_from_str("80871224585914546619083218645595");
        fft(&mut signal, 100);
        assert_eq!(signal[..8], signal_from_str("24176176"));

        let mut signal = signal_from_str("19617804207202209144916044189917");
        fft(&mut signal, 100);
        assert_eq!(signal[..8], signal_from_str("73745418"));

        let mut signal = signal_from_str("69317163492948606335995924319873");
        fft(&mut signal, 100);
        assert_eq!(signal[..8], signal_from_str("52432133"));
    }

    #[test]
    fn part_2() {
        assert_eq!(part_two(signal_from_str("03036732577212944063491565474664")), 84462026);
        assert_eq!(part_two(signal_from_str("02935109699940807407585447034323")), 78725270);
        assert_eq!(part_two(signal_from_str("03081770884921959731165446850517")), 53553731);
    }
}