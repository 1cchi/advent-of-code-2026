//! Advent of Code 2026 Day 11
//!
//! 実行: `cargo run --release -p day20261211 -- [1|2] [input path]`

use std::{collections::HashMap, env, fs, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// acc = acc + X
    Add(i128),
    /// acc = X - acc
    Sub(i128),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    Always,
    Lt(i128),
    Gt(i128),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Inst {
    op: Op,
    cond: Cond,
}

impl Cond {
    fn holds(self, acc: i128) -> bool {
        match self {
            Cond::Always => true,
            Cond::Lt(y) => acc < y,
            Cond::Gt(y) => acc > y,
        }
    }
}

impl Op {
    fn apply(self, acc: i128) -> i128 {
        match self {
            Op::Add(x) => acc + x,
            Op::Sub(x) => x - acc,
        }
    }
}

fn parse(input: &str) -> Vec<Inst> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let rest = line.strip_prefix("acc = ").expect("acc = prefix");
            let (expr, cond) = match rest.split_once(" if acc ") {
                Some((e, c)) => {
                    let (sym, y) = c.split_once(' ').expect("condition");
                    let y: i128 = y.parse().expect("cond number");
                    let cond = match sym {
                        "<" => Cond::Lt(y),
                        ">" => Cond::Gt(y),
                        _ => panic!("bad condition {sym}"),
                    };
                    (e, cond)
                }
                None => (rest, Cond::Always),
            };
            let op = if let Some(x) = expr.strip_prefix("acc + ") {
                Op::Add(x.parse().expect("add number"))
            } else if let Some(x) = expr.strip_suffix(" - acc") {
                Op::Sub(x.parse().expect("sub number"))
            } else {
                panic!("bad expression {expr}")
            };
            Inst { op, cond }
        })
        .collect()
}

fn run(prog: &[Inst], mut acc: i128) -> i128 {
    for inst in prog {
        if inst.cond.holds(acc) {
            acc = inst.op.apply(acc);
        }
    }
    acc
}

fn part1(input: &str) -> i128 {
    run(&parse(input), 2026)
}

/// 閉区間 `[lo, hi]` (空なら `None` で表す)。
type Range = (i128, i128);

/// 「整数全体」の代わりに使う十分大きな範囲。
const INF: i128 = 1 << 100;

fn nonempty((lo, hi): Range) -> Option<Range> {
    (lo <= hi).then_some((lo, hi))
}

impl Op {
    /// 区間の像 (平行移動または反転)。
    fn apply_range(self, (lo, hi): Range) -> Range {
        match self {
            Op::Add(x) => (lo + x, hi + x),
            Op::Sub(x) => (x - hi, x - lo),
        }
    }

    /// 区間の逆像。`Sub` は自分自身が逆写像。
    fn invert_range(self, (lo, hi): Range) -> Range {
        match self {
            Op::Add(x) => (lo - x, hi - x),
            Op::Sub(_) => self.apply_range((lo, hi)),
        }
    }
}

impl Cond {
    /// 区間を (条件が成り立つ部分, 成り立たない部分) に分ける。
    fn split(self, (lo, hi): Range) -> (Option<Range>, Option<Range>) {
        match self {
            Cond::Always => (nonempty((lo, hi)), None),
            Cond::Lt(y) => (nonempty((lo, hi.min(y - 1))), nonempty((lo.max(y), hi))),
            Cond::Gt(y) => (nonempty((lo.max(y + 1), hi)), nonempty((lo, hi.min(y)))),
        }
    }
}

/// 終値 `target` に到達し得る「命令 i の直前の acc」の範囲 (凸包) を後ろから求める。
fn reachable_hulls(prog: &[Inst], target: i128) -> Vec<Option<Range>> {
    let mut hulls = vec![None; prog.len() + 1];
    hulls[prog.len()] = Some((target, target));
    for (i, inst) in prog.iter().enumerate().rev() {
        hulls[i] = hulls[i + 1].and_then(|h| {
            let (taken, _) = inst.cond.split(inst.op.invert_range(h));
            let (_, skipped) = inst.cond.split(h);
            match (taken, skipped) {
                (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))),
                (a, b) => a.or(b),
            }
        });
    }
    hulls
}

struct Counter<'a> {
    prog: &'a [Inst],
    target: i128,
    hulls: Vec<Option<Range>>,
    memo: HashMap<(usize, Range), u128>,
}

impl Counter<'_> {
    /// 命令 i の直前に acc ∈ range だったとき、最後に target になる値の個数。
    fn count(&mut self, i: usize, range: Range) -> u128 {
        // 到達可能範囲の外は寄与しないので切り詰める。これで状態が大きく合流する。
        let Some((hlo, hhi)) = self.hulls[i] else {
            return 0;
        };
        let Some(range) = nonempty((range.0.max(hlo), range.1.min(hhi))) else {
            return 0;
        };
        if i == self.prog.len() {
            return u128::from(range.0 <= self.target && self.target <= range.1);
        }
        if let Some(&c) = self.memo.get(&(i, range)) {
            return c;
        }
        let inst = self.prog[i];
        let (taken, skipped) = inst.cond.split(range);
        let mut total = 0;
        if let Some(r) = taken {
            total += self.count(i + 1, inst.op.apply_range(r));
        }
        if let Some(r) = skipped {
            total += self.count(i + 1, r);
        }
        self.memo.insert((i, range), total);
        total
    }
}

/// 出力が `target` になる入力の個数。
fn count_preimages(prog: &[Inst], target: i128) -> u128 {
    let mut c = Counter {
        prog,
        target,
        hulls: reachable_hulls(prog, target),
        memo: HashMap::new(),
    };
    c.count(0, (-INF, INF))
}

fn part2(input: &str) -> u128 {
    count_preimages(&parse(input), 2026)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let part = args.first().map(String::as_str).unwrap_or("all");
    let path = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt"));
    let input =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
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

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 40);
    }

    #[test]
    fn matches_brute_force() {
        let prog = parse(EXAMPLE);
        for target in [2026, 3545, 2380, 100] {
            let brute = (-10_000..10_000)
                .filter(|&x| run(&prog, x) == target)
                .count();
            assert_eq!(
                count_preimages(&prog, target),
                brute as u128,
                "target {target}"
            );
        }
    }
}
