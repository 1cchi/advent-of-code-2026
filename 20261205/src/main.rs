//! Advent of Code 2026 Day 5: Rhythmic Factory
//!
//! 実行: `cargo run --release -p day20261205 -- [1|2] [input path]`

use std::collections::HashSet;
use std::{env, fs, path::PathBuf};

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|tok| {
            let t = tok.trim_start_matches('[').trim_end_matches(']');
            if t == "oct" {
                Button::Oct
            } else if t == "bksp" {
                Button::Bksp
            } else if let Some(a) = t.strip_prefix('*') {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = t.strip_prefix('/') {
                Button::Div(a.parse().unwrap())
            } else if let Some((a, b)) = t.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                Button::Append(t.to_string())
            }
        })
        .collect()
}

fn press(v: u128, b: &Button) -> Option<u128> {
    match b {
        Button::Append(a) => {
            if v == 0 {
                a.parse().ok()
            } else {
                format!("{v}{a}").parse().ok()
            }
        }
        Button::Mul(a) => v.checked_mul(*a),
        Button::Div(a) => Some(v / a),
        Button::Replace(a, b) => v.to_string().replace(a.as_str(), b).parse().ok(),
        Button::Oct => format!("{v:o}").parse().ok(),
        Button::Bksp => Some(v / 10),
    }
}

/// `presses` 回以下で到達できる値の集合 (BFS)。`limit` を超える値になる押下は無効。
fn reachable_with(buttons: &[Button], presses: usize, limit: u128) -> HashSet<u128> {
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                if let Some(w) = press(v, b).filter(|&w| w <= limit) {
                    if seen.insert(w) {
                        next.push(w);
                    }
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    seen
}

fn reachable(buttons: &[Button], presses: usize) -> HashSet<u128> {
    reachable_with(buttons, presses, u128::MAX)
}

fn part1(input: &str) -> u128 {
    reachable(&parse(input), 3).iter().sum()
}

/// 画面は 4 桁まで: 値の空間は 0..=9999 に閉じるので BFS で全探索
fn part2(input: &str) -> u128 {
    reachable_with(&parse(input), usize::MAX, 9999).iter().sum()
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

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
        assert_eq!(reachable(&parse(EXAMPLE), 3).len(), 22);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }

    #[test]
    fn buttons() {
        assert_eq!(press(123, &Button::Mul(11)), Some(1353));
        assert_eq!(press(118, &Button::Div(7)), Some(16));
        assert_eq!(press(101, &Button::Replace("1".into(), "8".into())), Some(808));
        assert_eq!(press(0, &Button::Replace("0".into(), "8".into())), Some(8));
        assert_eq!(press(123, &Button::Oct), Some(173));
        assert_eq!(press(173, &Button::Oct), Some(255));
        assert_eq!(press(26, &Button::Bksp), Some(2));
        assert_eq!(press(0, &Button::Append("3".into())), Some(3));
        assert_eq!(press(3, &Button::Append("3".into())), Some(33));
    }
}
