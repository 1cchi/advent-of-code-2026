//! Advent of Code 2026 Day 10
//!
//! 実行: `cargo run --release -p day20261210 -- [1|2] [input path]`

use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    path::PathBuf,
};

/// 1 つの領域: グリッドとロボット・シェルターの座標
struct Region {
    grid: Vec<Vec<u8>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

fn parse(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .map(|block| {
            let grid: Vec<Vec<u8>> = block.lines().map(|l| l.as_bytes().to_vec()).collect();
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (r, row) in grid.iter().enumerate() {
                for (c, &ch) in row.iter().enumerate() {
                    match ch {
                        b'@' => robots.push((r, c)),
                        b'S' => shelters.push((r, c)),
                        _ => {}
                    }
                }
            }
            Region { grid, robots, shelters }
        })
        .collect()
}

/// start から全マスへの BFS 距離 (壁 `#` 以外は通行可。他ロボットは無視)
fn bfs(grid: &[Vec<u8>], start: (usize, usize)) -> Vec<Vec<u32>> {
    let mut dist = vec![vec![u32::MAX; grid[0].len()]; grid.len()];
    let mut q = VecDeque::new();
    dist[start.0][start.1] = 0;
    q.push_back(start);
    while let Some((r, c)) = q.pop_front() {
        let d = dist[r][c];
        for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if nr < 0 || nc < 0 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if nr >= grid.len() || nc >= grid[nr].len() || grid[nr][nc] == b'#' {
                continue;
            }
            if dist[nr][nc] == u32::MAX {
                dist[nr][nc] = d + 1;
                q.push_back((nr, nc));
            }
        }
    }
    dist
}

/// ロボットとシェルターの最小コスト完全マッチング (ビット DP)。
/// ロボットは区別されないので、衝突しそうなときは「役割を交換」すれば
/// 手数を増やさずに回避でき、マッチングの下界がそのまま答えになる。
fn min_cost(region: &Region) -> u64 {
    let n = region.robots.len();
    let cost: Vec<Vec<u64>> = region
        .robots
        .iter()
        .map(|&r| {
            let d = bfs(&region.grid, r);
            region
                .shelters
                .iter()
                .map(|&(sr, sc)| match d[sr][sc] {
                    u32::MAX => u64::MAX / 4,
                    x => x as u64,
                })
                .collect()
        })
        .collect();
    let m = region.shelters.len();
    let mut dp = vec![u64::MAX; 1 << m];
    dp[0] = 0;
    for mask in 0..(1usize << m) {
        let i = mask.count_ones() as usize;
        if i >= n || dp[mask] == u64::MAX {
            continue;
        }
        for (j, &c) in cost[i].iter().enumerate() {
            if mask & (1 << j) == 0 {
                let nm = mask | (1 << j);
                dp[nm] = dp[nm].min(dp[mask] + c);
            }
        }
    }
    (0..(1usize << m))
        .filter(|mask| mask.count_ones() as usize == n)
        .map(|mask| dp[mask])
        .min()
        .unwrap()
}

fn part1(input: &str) -> u64 {
    parse(input).iter().map(min_cost).product()
}

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// 1 体のロボットを「入力 = 方向、状態 = いるマス」の決定性オートマトンとして表す
struct Automaton {
    /// trans[state][dir] = 移動後の状態 (壁なら同じ状態)
    trans: Vec<[u16; 4]>,
    start: u16,
    accept: Vec<bool>,
}

/// ロボットが到達できるマスに番号を振り、遷移表を作る
fn automaton(grid: &[Vec<u8>], start: (usize, usize)) -> Automaton {
    let open = |r: i32, c: i32| {
        r >= 0
            && c >= 0
            && (r as usize) < grid.len()
            && (c as usize) < grid[r as usize].len()
            && grid[r as usize][c as usize] != b'#'
    };
    let mut id: HashMap<(usize, usize), u16> = HashMap::new();
    let mut cells = vec![start];
    id.insert(start, 0);
    let mut i = 0;
    while i < cells.len() {
        let (r, c) = cells[i];
        for (dr, dc) in DIRS {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if open(nr, nc) {
                let n = (nr as usize, nc as usize);
                if let std::collections::hash_map::Entry::Vacant(e) = id.entry(n) {
                    e.insert(cells.len() as u16);
                    cells.push(n);
                }
            }
        }
        i += 1;
    }
    let trans = cells
        .iter()
        .enumerate()
        .map(|(k, &(r, c))| {
            let mut t = [k as u16; 4];
            for (d, (dr, dc)) in DIRS.iter().enumerate() {
                let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                if open(nr, nc) {
                    t[d] = id[&(nr as usize, nc as usize)];
                }
            }
            t
        })
        .collect();
    let accept = cells.iter().map(|&(r, c)| grid[r][c] == b'S').collect();
    Automaton { trans, start: 0, accept }
}

/// 各ロボットの区画が壁で仕切られ互いに素であることを確認する
/// (このとき同報モードでもロボット同士は衝突しない)
fn assert_disjoint(region: &Region) {
    let mut owner = HashSet::new();
    for &r in &region.robots {
        let mut seen = HashSet::new();
        let mut q = vec![r];
        seen.insert(r);
        while let Some((y, x)) = q.pop() {
            for (dy, dx) in DIRS {
                let n = ((y as i32 + dy) as usize, (x as i32 + dx) as usize);
                if region.grid[n.0][n.1] != b'#' && seen.insert(n) {
                    q.push(n);
                }
            }
        }
        for c in seen {
            assert!(owner.insert(c), "robot areas overlap");
        }
    }
}

const INF: u16 = u16::MAX;

/// ロボットの部分集合 (最大 3 体) について、位置の組 → 全員が同時にシェルターにいる
/// 状態までの正確な最短手数を、ゴールからの逆向き BFS で求めた表。
struct SubsetTable {
    members: Vec<usize>,
    sizes: Vec<usize>,
    dist: Vec<u16>,
}

impl SubsetTable {
    fn new(autos: &[Automaton], members: Vec<usize>) -> Self {
        let sizes: Vec<usize> = members.iter().map(|&m| autos[m].trans.len()).collect();
        let total: usize = sizes.iter().product();
        // preds[i][d][x] = 方向 d で x に移る状態の一覧
        let preds: Vec<Vec<Vec<Vec<u16>>>> = members
            .iter()
            .map(|&m| {
                let a = &autos[m];
                let mut p = vec![vec![Vec::new(); a.trans.len()]; 4];
                for (s, t) in a.trans.iter().enumerate() {
                    for d in 0..4 {
                        p[d][t[d] as usize].push(s as u16);
                    }
                }
                p
            })
            .collect();
        let decode = |mut idx: usize| -> Vec<usize> {
            let mut v = vec![0; sizes.len()];
            for i in (0..sizes.len()).rev() {
                v[i] = idx % sizes[i];
                idx /= sizes[i];
            }
            v
        };
        let encode = |v: &[usize]| v.iter().zip(&sizes).fold(0, |acc, (&x, &n)| acc * n + x);
        let mut dist = vec![INF; total];
        let mut q = VecDeque::new();
        for (idx, d) in dist.iter_mut().enumerate() {
            let v = decode(idx);
            if v.iter().zip(&members).all(|(&x, &m)| autos[m].accept[x]) {
                *d = 0;
                q.push_back(idx);
            }
        }
        while let Some(idx) = q.pop_front() {
            let v = decode(idx);
            let nd = dist[idx] + 1;
            for (d, _) in DIRS.iter().enumerate() {
                // 各メンバーの前者の直積をたどる
                let lists: Vec<&Vec<u16>> = (0..v.len()).map(|i| &preds[i][d][v[i]]).collect();
                if lists.iter().any(|l| l.is_empty()) {
                    continue;
                }
                let mut ix = vec![0usize; v.len()];
                loop {
                    let pv: Vec<usize> = (0..v.len()).map(|i| lists[i][ix[i]] as usize).collect();
                    let p = encode(&pv);
                    if dist[p] == INF {
                        dist[p] = nd;
                        q.push_back(p);
                    }
                    let mut i = 0;
                    while i < v.len() {
                        ix[i] += 1;
                        if ix[i] < lists[i].len() {
                            break;
                        }
                        ix[i] = 0;
                        i += 1;
                    }
                    if i == v.len() {
                        break;
                    }
                }
            }
        }
        SubsetTable { members, sizes, dist }
    }

    fn get(&self, pos: &[u16]) -> u16 {
        let idx = self
            .members
            .iter()
            .zip(&self.sizes)
            .fold(0, |acc, (&m, &n)| acc * n + pos[m] as usize);
        self.dist[idx]
    }
}

/// 全ロボットの位置の組を状態とした A* 探索 (同報モード)。
/// ヒューリスティックは「3 体ずつの部分問題の正確な最短手数」の最大値。
/// 部分問題は元の問題の緩和なので許容的かつ無矛盾 (consistent)。
fn broadcast_cost(region: &Region) -> u64 {
    assert_disjoint(region);
    let autos: Vec<Automaton> = region
        .robots
        .iter()
        .map(|&r| automaton(&region.grid, r))
        .collect();
    let n = autos.len();
    let k = n.min(3);
    let mut tables = Vec::new();
    let mut combo: Vec<usize> = (0..k).collect();
    loop {
        tables.push(SubsetTable::new(&autos, combo.clone()));
        // 次の組合せ
        let mut i = k;
        while i > 0 && combo[i - 1] == n - k + i - 1 {
            i -= 1;
        }
        if i == 0 {
            break;
        }
        combo[i - 1] += 1;
        for j in i..k {
            combo[j] = combo[j - 1] + 1;
        }
    }
    let h = |pos: &[u16]| tables.iter().map(|t| t.get(pos)).max().unwrap();

    let start: Vec<u16> = autos.iter().map(|a| a.start).collect();
    let h0 = h(&start);
    assert!(h0 != INF, "no solution");
    // バケット付き優先度キュー (f 値ごと)、g は HashMap で管理
    let mut best: HashMap<Vec<u16>, u16> = HashMap::new();
    best.insert(start.clone(), 0);
    let mut buckets: Vec<Vec<(Vec<u16>, u16)>> = vec![Vec::new(); h0 as usize + 1];
    buckets[h0 as usize].push((start, 0));
    let mut f = h0 as usize;
    while f < buckets.len() {
        while let Some((pos, g)) = buckets[f].pop() {
            if best[&pos] < g {
                continue;
            }
            if pos.iter().zip(&autos).all(|(&x, a)| a.accept[x as usize]) {
                return g as u64;
            }
            for d in 0..4 {
                let next: Vec<u16> = pos
                    .iter()
                    .zip(&autos)
                    .map(|(&x, a)| a.trans[x as usize][d])
                    .collect();
                let ng = g + 1;
                if best.get(&next).is_some_and(|&b| b <= ng) {
                    continue;
                }
                let hn = h(&next);
                if hn == INF {
                    continue;
                }
                let nf = (ng + hn) as usize;
                if nf >= buckets.len() {
                    buckets.resize(nf + 1, Vec::new());
                }
                best.insert(next.clone(), ng);
                buckets[nf].push((next, ng));
            }
        }
        f += 1;
    }
    panic!("no solution")
}

fn part2(input: &str) -> u64 {
    parse(input).iter().map(broadcast_cost).product()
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

    const EXAMPLE: &str = "###################\n\
#@#...#@....#@....#\n\
#.#.#.#.###.#.#####\n\
#...#.#.#.#.#.#...#\n\
#.#####.#.#.#.#.#.#\n\
#....S#...#S#...#S#\n\
###################\n\
\n\
#########################\n\
#@..#.#@....#@..#.#@....#\n\
#.###.#.#####.#.#.#####.#\n\
#.....#.#...#.#.#.#.#...#\n\
#####.#.#.###.###.#.#.###\n\
#....S#....S#....S#....S#\n\
#########################\n\
\n\
#########################\n\
#@..#...#@....#.#@......#\n\
#.#.#.#.#.#####.#.#.#####\n\
#.#...#.#.#.....#.#.....#\n\
#.#######.#.###.#.#####.#\n\
#...#...#.#...#.#.#...#.#\n\
#.#.#.###.###.#.#.###.#.#\n\
#.#....S#.....#S#...#..S#\n\
#########################\n\
";

    #[test]
    fn example_regions() {
        let costs: Vec<u64> = parse(EXAMPLE).iter().map(min_cost).collect();
        assert_eq!(costs, vec![28, 36, 48]);
    }

    #[test]
    fn example_regions_broadcast() {
        let costs: Vec<u64> = parse(EXAMPLE).iter().map(broadcast_cost).collect();
        assert_eq!(costs, vec![21, 16, 34]);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 21 * 16 * 34);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 48384);
    }
}
