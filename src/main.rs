use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn main() {
    let path = Path::new("input.txt");
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let re = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();

    let mut sum = 0;

    for line in reader.lines() {
        let line = line.unwrap();

        for cap in re.captures_iter(&line) {
            let x: i32 = cap[1].parse().unwrap();
            let y: i32 = cap[2].parse().unwrap();

            sum += x * y;
        }
    }

    println!("Sum: {}", sum);
}
