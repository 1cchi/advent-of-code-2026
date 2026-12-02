//! Advent of Code 2026 Day 2: Fulminating Farmland
//!
//! 実行: `cargo run --release -p day20261202 -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

/// 色の並び順。ウェイポイントは位置 i に COLORS[i % 6] が並ぶ。
const COLORS: [u8; 6] = *b"roygbv";

/// 色文字を 0..6 の番号に変換する。
fn color_index(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&x| x == c)
        .unwrap_or_else(|| panic!("bad color: {:?}", c as char))
}

/// プログラム (色の列) を番号の列にする。空白・改行は無視。
fn parse(input: &str) -> Vec<usize> {
    input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(color_index)
        .collect()
}

/// 現在の色 `cur` から次の色 `target` のウェイポイントまでの距離 (1..=6)。
fn step(cur: usize, target: usize) -> u64 {
    ((target + 6 - cur - 1) % 6 + 1) as u64
}

/// 赤から出発し、各命令の色の「次の」ウェイポイントへ進んだ総距離。
fn part1(input: &str) -> u64 {
    let mut cur = 0;
    let mut total = 0;
    for t in parse(input) {
        total += step(cur, t);
        cur = t;
    }
    total
}

/// 命令を並べ替え、毎回「最も遠くへ進める」色を貪欲に選んだときの総距離。
///
/// 現在色 `cur` から見た距離は、同じ色が 6、ひとつ前の色 (cur-1) が 5、…、
/// 次の色 (cur+1) が 1。残数のある色をこの順に探せばよい。
fn part2(input: &str) -> u64 {
    let mut counts = [0usize; 6];
    let prog = parse(input);
    for &c in &prog {
        counts[c] += 1;
    }
    let mut cur = 0;
    let mut total = 0;
    for _ in 0..prog.len() {
        let next = (0..6)
            .map(|k| (cur + 6 - k) % 6)
            .find(|&c| counts[c] > 0)
            .expect("instructions remain");
        counts[next] -= 1;
        total += step(cur, next);
        cur = next;
    }
    total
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

    const EXAMPLE: &str = "obbvb";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part2_matches_rearranged_part1() {
        // 例題の並べ替え結果を Part 1 で歩かせても同じ距離になる
        assert_eq!(part1("rrbbyy"), 32);
        assert_eq!(part1("rvvvbg"), 33);
    }
}
