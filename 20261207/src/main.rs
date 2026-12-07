//! Advent of Code 2026 Day 7: Lava Flows
//!
//! 実行: `cargo run --release -p day20261207 -- [1|2] [input path]`

use std::collections::{BTreeMap, HashMap};
use std::{env, fs, path::PathBuf};

type P = (i64, i64);

#[derive(Debug, Clone)]
enum Rule {
    At(P),
    Offset(String, P),
    Between(String, String),
}

fn parse_pair(s: &str) -> P {
    let (a, b) = s.trim().split_once(',').expect("comma");
    (a.trim().parse().unwrap(), b.trim().parse().unwrap())
}

fn parse(input: &str) -> HashMap<String, Rule> {
    let mut rules = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("is");
        let rule = if let Some(p) = rest.strip_prefix("at ") {
            Rule::At(parse_pair(p))
        } else if let Some(r) = rest.strip_prefix("between ") {
            let (a, b) = r.split_once(" and ").expect("and");
            Rule::Between(a.trim().to_string(), b.trim().to_string())
        } else {
            let (d, from) = rest.split_once(" from ").expect("from");
            Rule::Offset(from.trim().to_string(), parse_pair(d))
        };
        rules.insert(name.to_string(), rule);
    }
    rules
}

/// 依存をたどってメモ化しながら座標を求める。
fn resolve(name: &str, rules: &HashMap<String, Rule>, memo: &mut HashMap<String, P>) -> P {
    if let Some(&p) = memo.get(name) {
        return p;
    }
    let p = match &rules[name] {
        Rule::At(p) => *p,
        Rule::Offset(from, (dx, dy)) => {
            let (x, y) = resolve(from, rules, memo);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = resolve(a, rules, memo);
            let (bx, by) = resolve(b, rules, memo);
            assert!((ax + bx) % 2 == 0 && (ay + by) % 2 == 0, "non-integer midpoint at {name}");
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };
    memo.insert(name.to_string(), p);
    p
}

fn part1(input: &str) -> String {
    let rules = parse(input);
    let (x, y) = resolve("SHOVEL", &rules, &mut HashMap::new());
    format!("{x},{y}")
}

/// 1 本のルール = 1 本の一次方程式 `Σ coef·var = c` (x, y で係数は共通、定数だけ違う)。
struct Eq {
    terms: Vec<(usize, i64)>,
    c: P,
}

/// 名前を添字に詰め直し、すべての行 (重複定義も含む) を方程式にする。
fn equations(input: &str) -> (HashMap<String, usize>, Vec<Eq>) {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |s: &str| {
        let n = ids.len();
        *ids.entry(s.to_string()).or_insert(n)
    };
    let mut eqs = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("is");
        let z = id(name);
        let eq = if let Some(p) = rest.strip_prefix("at ") {
            Eq { terms: vec![(z, 1)], c: parse_pair(p) }
        } else if let Some(r) = rest.strip_prefix("between ") {
            // 2Z - A - B = 0
            let (a, b) = r.split_once(" and ").expect("and");
            let (a, b) = (id(a.trim()), id(b.trim()));
            Eq { terms: vec![(z, 2), (a, -1), (b, -1)], c: (0, 0) }
        } else {
            // Z - F = d
            let (d, from) = rest.split_once(" from ").expect("from");
            Eq { terms: vec![(z, 1), (id(from.trim()), -1)], c: parse_pair(d) }
        };
        eqs.push(eq);
    }
    (ids, eqs)
}

fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

fn to_mod(v: i64, m: u64) -> u64 {
    v.rem_euclid(m as i64) as u64
}

/// 素数 m を法としてガウス・ジョルダン消去し、`target` が一意に決まればその値 (剰余) を返す。
/// 行は疎なので `BTreeMap` で持ち、列 0..n が変数、定数は (cx, cy) として別に持つ。
fn solve_mod(eqs: &[Eq], target: usize, m: u64) -> Option<(u64, u64)> {
    type Row = (BTreeMap<usize, u64>, u64, u64);
    let mut pivots: HashMap<usize, Row> = HashMap::new();
    // row -= f * other
    let sub = |row: &mut Row, f: u64, other: &Row| {
        for (&k, &v) in &other.0 {
            let e = row.0.entry(k).or_insert(0);
            *e = (*e + m - mul_mod(f, v, m)) % m;
            if *e == 0 {
                row.0.remove(&k);
            }
        }
        row.1 = (row.1 + m - mul_mod(f, other.1, m)) % m;
        row.2 = (row.2 + m - mul_mod(f, other.2, m)) % m;
    };
    for eq in eqs {
        let mut row: Row = (BTreeMap::new(), to_mod(eq.c.0, m), to_mod(eq.c.1, m));
        for &(k, v) in &eq.terms {
            let e = row.0.entry(k).or_insert(0);
            *e = (*e + to_mod(v, m)) % m;
            if *e == 0 {
                row.0.remove(&k);
            }
        }
        // 既存のピボット変数を消す (ピボット行は正規化済み: ピボット係数 1)
        while let Some(k) = row.0.keys().copied().find(|k| pivots.contains_key(k)) {
            let f = row.0[&k];
            sub(&mut row, f, &pivots[&k]);
        }
        let Some(&p) = row.0.keys().next() else {
            assert!(row.1 == 0 && row.2 == 0, "inconsistent instructions");
            continue;
        };
        // ピボット係数を 1 にし、他のピボット行から p を消す
        let inv = pow_mod(row.0[&p], m - 2, m);
        for v in row.0.values_mut() {
            *v = mul_mod(*v, inv, m);
        }
        row.1 = mul_mod(row.1, inv, m);
        row.2 = mul_mod(row.2, inv, m);
        for other in pivots.values_mut() {
            if let Some(&f) = other.0.get(&p) {
                sub(other, f, &row);
            }
        }
        pivots.insert(p, row);
    }
    let (row, cx, cy) = pivots.get(&target)?;
    (row.len() == 1).then_some((*cx, *cy))
}

fn from_mod(v: u64, m: u64) -> i64 {
    if v > m / 2 { v as i64 - m as i64 } else { v as i64 }
}

/// すべてのルールを連立一次方程式として解き、`name` の座標を求める。
/// 有理数の分母爆発を避けるため 2 つの大きな素数で解き、一致 (= 整数解) を確認する。
fn locate(input: &str, name: &str) -> P {
    let (ids, eqs) = equations(input);
    let target = ids[name];
    let primes = [(1u64 << 61) - 1, 4_611_686_018_427_387_847];
    let sols: Vec<P> = primes
        .iter()
        .map(|&m| {
            let (x, y) = solve_mod(&eqs, target, m).expect("not uniquely determined");
            (from_mod(x, m), from_mod(y, m))
        })
        .collect();
    assert_eq!(sols[0], sols[1], "solution is not an integer point");
    sols[0]
}

fn part2(input: &str) -> String {
    let (x, y) = locate(input, "X");
    format!("{x},{y}")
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

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn example_solver_matches_part1() {
        assert_eq!(locate(EXAMPLE, "SHOVEL"), (10185, 13797));
    }

    /// X は直接定義されず、Q の 2 通りの定義から逆算される。
    const EXAMPLE2: &str = "A is at 0,0
B is +4,+2 from X
Q is between A and B
Q is at 3,1
";

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE2), "2,0");
    }
}
