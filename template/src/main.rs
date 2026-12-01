//! Advent of Code 2026 Day {{DAY}}
//!
//! 実行: `cargo run --release -p day{{DATE}} -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

fn part1(input: &str) -> u64 {
    let _ = input;
    todo!("part 1")
}

fn part2(input: &str) -> u64 {
    let _ = input;
    todo!("part 2")
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let part = args.first().map(String::as_str).unwrap_or("all");
    let path = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"));
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    match part {
        "1" => println!("{}", part1(&input)),
        "2" => println!("{}", part2(&input)),
        _ => {
            println!("Part 1: {}", part1(&input));
            println!("Part 2: {}", part2(&input));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    #[ignore = "fill in example"]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }
}
