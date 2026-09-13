use std::{env, fs};
use std::path::PathBuf;

const WIDTH: usize = 25;
const HEIGHT: usize = 6;

struct SifImage {
    raw_data: String,
    width: usize,
    height: usize
}

impl SifImage {
    fn layers(&self) -> Vec<&str> {
        let mut remaining = &self.raw_data[..];
        let mut layers = Vec::new();
        while let Some((layer, r)) = remaining.split_at_checked(self.width * self.height) {
            layers.push(layer);
            remaining = r;
        };
        layers
    }

    fn decode(&self) -> String {
        let layers = self.layers();
        let mut decoded = String::from(layers[0]);
        layers[1..]
            .iter()
            .for_each(|&layer| {
                decoded = decoded
                    .chars()
                    .zip(layer.chars())
                    .map(|(i, l)| if i == '2' { l } else { i })
                    .collect();
            });

        decoded
    }
}

fn read_input(filename: &str) -> SifImage {
    SifImage { raw_data: String::from(fs::read_to_string(filename).unwrap().trim()), width: WIDTH, height: HEIGHT }
}

fn part_one(image: SifImage) -> usize {

    let most_filled = *image
        .layers()
        .iter()
        .min_by_key(|&l| l.matches('0').count())
        .unwrap();

    most_filled.matches('1').count() * most_filled.matches('2').count()
}

fn part_two(image: SifImage) -> String {
    image
        .decode()
        .chars()
        .map(|c| if c == '1' {'@'} else {' '} )
        .enumerate()
        .flat_map(|(i, c)| {
            if i % image.width == image.width - 1 {
                vec![c, '\n']
            }
            else {
                vec![c]
            }
        })
        .collect::<String>()
}

fn main() {
    let part = 2;//env::args().nth(1).unwrap().parse::<i32>().unwrap();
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
    fn layering() {
        let image = SifImage { raw_data: String::from("123456789012"), width: 3, height: 2 };
        assert_eq!(image.layers(), vec!["123456", "789012"]);
        let image = SifImage { raw_data: String::from("0222112222120000"), width: 2, height: 2 };
        assert_eq!(image.layers(), vec!["0222", "1122", "2212", "0000"]);
    }

    #[test]
    fn decoding() {
        let image = SifImage { raw_data: String::from("0222112222120000"), width: 2, height: 2 };
        assert_eq!(image.decode(), "0110");
    }
}