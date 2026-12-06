//! Advent of Code 2026 Day 6: Obscured Airfield
//!
//! 実行: `cargo run --release -p day20261206 -- [1|2] [input path]`

use std::collections::{HashMap, VecDeque};
use std::{env, fs, path::PathBuf};

/// 無向グラフ。ノード ID を 0..n の添字に詰め直す。
struct Graph {
    ids: Vec<u64>,
    adj: Vec<Vec<usize>>,
}

fn parse(input: &str) -> Graph {
    let mut index: HashMap<u64, usize> = HashMap::new();
    let mut ids = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut idx = |id: u64, ids: &mut Vec<u64>, adj: &mut Vec<Vec<usize>>| {
        *index.entry(id).or_insert_with(|| {
            ids.push(id);
            adj.push(Vec::new());
            ids.len() - 1
        })
    };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once('-').expect("dash");
        let a = idx(a.trim().parse().unwrap(), &mut ids, &mut adj);
        for b in rest.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let b = idx(b.parse().unwrap(), &mut ids, &mut adj);
            if !adj[a].contains(&b) {
                adj[a].push(b);
                adj[b].push(a);
            }
        }
    }
    Graph { ids, adj }
}

fn bfs(g: &Graph, src: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; g.adj.len()];
    dist[src] = 0;
    let mut q = VecDeque::from([src]);
    while let Some(u) = q.pop_front() {
        for &v in &g.adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

/// 中心 = 四隅 (次数 2 のノード) すべてからの距離の最大値が最小のノード。
fn center(g: &Graph) -> usize {
    let corners: Vec<usize> = (0..g.adj.len()).filter(|&i| g.adj[i].len() == 2).collect();
    assert_eq!(corners.len(), 4, "grid must have 4 corners");
    let dists: Vec<Vec<usize>> = corners.iter().map(|&c| bfs(g, c)).collect();
    (0..g.adj.len())
        .min_by_key(|&i| dists.iter().map(|d| d[i]).max().unwrap())
        .unwrap()
}

/// 各ノードのグリッド座標 (列 x, 行 y) を求める。
/// 隅 A を原点、A から距離 n-1 にある隅 B を (n-1, 0) とすると
/// d_A = x + y, d_B = (n-1-x) + y なので x, y が解ける。
fn embed(g: &Graph) -> Vec<(i64, i64)> {
    let corners: Vec<usize> = (0..g.adj.len()).filter(|&i| g.adj[i].len() == 2).collect();
    assert_eq!(corners.len(), 4, "grid must have 4 corners");
    let da = bfs(g, corners[0]);
    let side = corners[1..].iter().map(|&c| da[c]).min().unwrap();
    let b = *corners[1..].iter().find(|&&c| da[c] == side).unwrap();
    let db = bfs(g, b);
    let side = side as i64;
    (0..g.adj.len())
        .map(|i| {
            let (a, b) = (da[i] as i64, db[i] as i64);
            ((a - b + side) / 2, (a + b - side) / 2)
        })
        .collect()
}

/// ガウス整数 (複素数) の演算
type C = (i64, i64);
fn sub(a: C, b: C) -> C {
    (a.0 - b.0, a.1 - b.1)
}
fn add(a: C, b: C) -> C {
    (a.0 + b.0, a.1 + b.1)
}
fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn conj(a: C) -> C {
    (a.0, -a.1)
}
/// a / b が割り切れるときだけ Some
fn div(a: C, b: C) -> Option<C> {
    let n = mul(a, conj(b));
    let d = b.0 * b.0 + b.1 * b.1;
    (d != 0 && n.0 % d == 0 && n.1 % d == 0).then(|| (n.0 / d, n.1 / d))
}

/// ID 1,2,3 の目標座標から相似変換 z ↦ k·f(z - p1) + t1 (f は恒等 or 共役) を決め、
/// `query` の座標を返す。
fn place(input: &str, anchors: [C; 3], query: u64) -> C {
    let g = parse(input);
    let pos = embed(&g);
    let at = |id: u64| pos[g.ids.iter().position(|&x| x == id).expect("id")];
    let p = [at(1), at(2), at(3)];
    let q = at(query);
    for flip in [false, true] {
        let f = |z: C| if flip { conj(z) } else { z };
        let Some(k) = div(sub(anchors[1], anchors[0]), f(sub(p[1], p[0]))) else {
            continue;
        };
        let map = |z: C| add(mul(k, f(sub(z, p[0]))), anchors[0]);
        if map(p[2]) == anchors[2] {
            return map(q);
        }
    }
    panic!("no consistent orientation");
}

fn part1(input: &str) -> u64 {
    let g = parse(input);
    g.ids[center(&g)]
}

fn part2(input: &str) -> String {
    let (x, y) = place(input, [(47, 30), (29, 59), (56, 35)], 2026);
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

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn example_part2() {
        assert_eq!(place(EXAMPLE, [(11, 20), (10, 22), (12, 20)], 7), (12, 22));
    }
}
