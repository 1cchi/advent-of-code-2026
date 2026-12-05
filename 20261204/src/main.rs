//! Advent of Code 2026 Day 4: Perilous Pier
//!
//! 実行: `cargo run --release -p day20261204 -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

/// `?` を任意の色とみなしたとき、バーコードを周期 `p` の繰り返しで作れるか。
fn fits_period(code: &[u8], p: usize) -> bool {
    (0..p).all(|r| {
        let mut seen = b'?';
        code.iter().skip(r).step_by(p).all(|&c| {
            if c == b'?' {
                true
            } else if seen == b'?' {
                seen = c;
                true
            } else {
                seen == c
            }
        })
    })
}

/// 最小の命令数 (= 最小周期)。空でも 1 命令は必要。
fn min_period(code: &[u8]) -> usize {
    (1..=code.len().max(1))
        .find(|&p| fits_period(code, p))
        .unwrap_or(code.len().max(1))
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| min_period(l.as_bytes()) as u64)
        .sum()
}

fn part2(input: &str) -> u64 {
    let code: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_period(&code) as u64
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

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    #[test]
    fn example_lines() {
        let want = [3, 2, 5, 4, 1, 1];
        for (l, w) in EXAMPLE.lines().zip(want) {
            assert_eq!(min_period(l.as_bytes()), w, "{l}");
        }
    }

    const EXAMPLE2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE2), 16);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }
}
