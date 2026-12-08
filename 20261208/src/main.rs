//! Advent of Code 2026 Day 8: Word Pass
//!
//! 実行: `cargo run --release -p day20261208 -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

struct Params {
    seed: Vec<u8>,
    start: u64,
    len: u64,
}

fn parse(input: &str) -> Params {
    let mut seed = None;
    let mut start = None;
    let mut len = None;
    for line in input.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "Seed" => seed = Some(v.as_bytes().to_vec()),
            "Password start" => start = Some(v.parse().expect("start")),
            "Password length" => len = Some(v.parse().expect("length")),
            _ => {}
        }
    }
    Params {
        seed: seed.expect("seed"),
        start: start.expect("start"),
        len: len.expect("length"),
    }
}

/// 文字列を素直に伸ばし、必要な長さに達したら切り出す。
fn part1(input: &str) -> String {
    let p = parse(input);
    let need = (p.start + p.len - 1) as usize;
    let mut s = p.seed.clone();
    let mut n = 1usize;
    while s.len() < need {
        // N 文字目 (1-indexed) から N 文字 = 0-indexed で [n-1, 2n-1)
        for i in (n - 1..2 * n - 1).rev() {
            s.push(s[i]);
        }
        n += 1;
    }
    let a = (p.start - 1) as usize;
    String::from_utf8(s[a..a + p.len as usize].to_vec()).unwrap()
}

/// ステップ k 完了後の長さ L_k = L0 + k(k+1)/2。
fn len_after(l0: u64, k: u64) -> u64 {
    l0 + k * (k + 1) / 2
}

/// 0-indexed の位置 p の文字を、文字列を作らずに求める。
///
/// p が seed の外なら、p を書き込んだステップ k (L_{k-1} <= p < L_k) と
/// その中のオフセット j を求める。ステップ k は 0-indexed で [k-1, 2k-1) を
/// 逆順にコピーするので、j 番目に書かれた文字は位置 2k-2-j の文字と等しい。
/// 位置はおよそ p → 2√(2p) と急激に縮むので、数回の反復で seed に落ちる。
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l0 = seed.len() as u64;
    while p >= l0 {
        // L_k > p となる最小の k を二分探索
        let (mut lo, mut hi) = (1u64, 1u64 << 32);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if len_after(l0, mid) > p {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let k = lo;
        let j = p - len_after(l0, k - 1);
        let src = 2 * k - 2 - j;
        debug_assert!(src < len_after(l0, k - 1));
        p = src;
    }
    seed[p as usize]
}

fn password(p: &Params, offset: u64) -> String {
    let a = p.start + offset - 1;
    (a..a + p.len)
        .map(|i| char_at(&p.seed, i) as char)
        .collect()
}

/// 開始位置に 10^14 を足す。文字列は作れないので位置を逆算する。
fn part2(input: &str) -> String {
    password(&parse(input), 100_000_000_000_000)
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

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn char_at_matches_brute_force() {
        let ex = "Seed: abcde\nPassword start: 1\nPassword length: 3000\n";
        assert_eq!(password(&parse(ex), 0), part1(ex));
    }

    #[test]
    fn example_full_string() {
        let ex = "Seed: abcde\nPassword start: 1\nPassword length: 71\n";
        assert_eq!(
            part1(ex),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }
}
