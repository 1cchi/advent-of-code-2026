//! Advent of Code 2026 Day 1: Dusty Shed
//!
//! 実行: `cargo run --release -p day20261201 -- [1|2] [input path]`

use std::{collections::HashMap, env, fs, path::PathBuf};

/// 入力 (1行に1つの ID) を読み、ID ごとの出現回数を数える。
fn count_ids(input: &str) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line.parse().unwrap_or_else(|_| panic!("bad id: {line:?}"));
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

/// (出現回数の降順, ID の昇順) で並べた (ID, 回数) の列。
fn ranked(input: &str) -> Vec<(u64, usize)> {
    let mut v: Vec<(u64, usize)> = count_ids(input).into_iter().collect();
    v.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// 並び順の先頭 3 つの ID の積。3 位が同数で決まらない場合は警告する。
fn product_of_first3(r: &[(u64, usize)]) -> u64 {
    assert!(r.len() >= 3, "need at least 3 distinct ids");
    if r.len() > 3 && r[2].1 == r[3].1 {
        eprintln!("warning: tie for 3rd place ({} vs {})", r[2].0, r[3].0);
    }
    r.iter().take(3).map(|&(id, _)| id).product()
}

/// 最頻出の 3 つの ID の積。
fn part1(input: &str) -> u64 {
    product_of_first3(&ranked(input))
}

/// 最も出現回数が少ない 3 つの ID の積。
fn part2(input: &str) -> u64 {
    let mut r = ranked(input);
    // 回数の昇順 (同数なら ID の昇順) に並べ替える
    r.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    product_of_first3(&r)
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

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }

    #[test]
    fn ranking_order() {
        let r = ranked(EXAMPLE);
        assert_eq!(r[0], (57, 6));
        assert_eq!(&r[1..3], &[(43, 5), (76, 4)]);
    }
}
