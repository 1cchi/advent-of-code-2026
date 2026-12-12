//! Advent of Code 2026 Day 12: Unfathomable Workshop
//!
//! 実行: `cargo run --release -p day20261212 -- [1|2] [input path]`
//!
//! 考え方: 各部屋 (mundane) の壁には各辺の中央に 1 つずつ扉がある。
//! 部屋の中身は「4 つの扉の間の距離行列」(4x4) に要約できる。
//! さらに入力では、再帰テンプレートの外周に置かれた部屋のうち、外向きの扉が
//! 部屋内の他の扉とつながっているのは各辺の中央だけになっている。
//! そのため k 回展開したブロックも「辺の中央の 4 扉」だけで外とつながり、
//! N×N 個の子ブロック (各 4x4 行列) をつないだグラフで Dijkstra するだけで
//! 親ブロックの 4x4 行列が得られる。これを展開回数だけ繰り返す。

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    env, fs,
    path::PathBuf,
};

const INF: u64 = u64::MAX / 4;
/// 扉の番号: 0=左, 1=右, 2=上, 3=下
type Mat = [[u64; 4]; 4];

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> (HashMap<char, Room>, usize) {
    let mut rooms = HashMap::new();
    let mut lines = input.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(rest) = line.trim().strip_prefix("Room \"") else {
            continue;
        };
        let name = rest.chars().next().expect("room name");
        let mut grids: Vec<Vec<String>> = Vec::new();
        while grids.len() < 2 {
            let mut g = Vec::new();
            while let Some(l) = lines.peek() {
                if l.trim().is_empty() {
                    if g.is_empty() {
                        lines.next();
                        continue;
                    }
                    break;
                }
                g.push(lines.next().unwrap().trim().to_string());
            }
            grids.push(g);
        }
        rooms.insert(
            name,
            Room {
                recursive: grids[0].iter().map(|s| s.chars().collect()).collect(),
                mundane: grids[1].iter().map(|s| s.bytes().collect()).collect(),
            },
        );
    }
    let n = rooms.values().next().expect("no rooms").recursive.len();
    (rooms, n)
}

/// 部屋内 BFS で 4 扉間の距離を求める。
fn mundane_matrix(g: &[Vec<u8>]) -> Mat {
    let n = g.len();
    let m = n / 2;
    let doors = [(m, 0), (m, n - 1), (0, m), (n - 1, m)];
    for &(r, c) in &doors {
        assert_eq!(g[r][c], b'.', "door must be at the middle of each wall");
    }
    let mut mat = [[INF; 4]; 4];
    for (a, &start) in doors.iter().enumerate() {
        let mut dist = vec![vec![INF; n]; n];
        let mut q = std::collections::VecDeque::new();
        dist[start.0][start.1] = 0;
        q.push_back(start);
        while let Some((r, c)) = q.pop_front() {
            let d = dist[r][c];
            let nbrs = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];
            for (nr, nc) in nbrs {
                if nr < n && nc < n && g[nr][nc] == b'.' && dist[nr][nc] == INF {
                    dist[nr][nc] = d + 1;
                    q.push_back((nr, nc));
                }
            }
        }
        for (b, &(r, c)) in doors.iter().enumerate() {
            mat[a][b] = dist[r][c];
        }
    }
    mat
}

/// N×N 個の子ブロック (各 4x4 行列) を並べたブロックの外側 4 扉間距離。
fn combine(grid: &[Vec<char>], mats: &HashMap<char, Mat>) -> Mat {
    let n = grid.len();
    let m = n / 2;
    let id = |r: usize, c: usize, door: usize| (r * n + c) * 4 + door;
    let total = n * n * 4;
    let outer = [id(m, 0, 0), id(m, n - 1, 1), id(0, m, 2), id(n - 1, m, 3)];
    let mut out = [[INF; 4]; 4];
    for (a, &src) in outer.iter().enumerate() {
        let mut dist = vec![INF; total];
        let mut heap = BinaryHeap::new();
        dist[src] = 0;
        heap.push(Reverse((0u64, src)));
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            let cell = u / 4;
            let (r, c, door) = (cell / n, cell % n, u % 4);
            let mat = &mats[&grid[r][c]];
            let mut relax = |v: usize, w: u64, dist: &mut Vec<u64>| {
                if w < INF && d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((d + w, v)));
                }
            };
            // 同じ子ブロック内の別の扉へ
            for (to, &w) in mat[door].iter().enumerate() {
                if to != door {
                    relax(id(r, c, to), w, &mut dist);
                }
            }
            // 隣の子ブロックの向かい合う扉へ (1 歩)
            match door {
                0 if c > 0 => relax(id(r, c - 1, 1), 1, &mut dist),
                1 if c + 1 < n => relax(id(r, c + 1, 0), 1, &mut dist),
                2 if r > 0 => relax(id(r - 1, c, 3), 1, &mut dist),
                3 if r + 1 < n => relax(id(r + 1, c, 2), 1, &mut dist),
                _ => {}
            }
        }
        for (b, &dst) in outer.iter().enumerate() {
            out[a][b] = dist[dst];
        }
    }
    out
}

/// `T` の再帰配置から `expansions` 回展開して mundane 配置した地図の左端→右端の最短歩数。
fn solve(input: &str, expansions: usize) -> u64 {
    let (rooms, _n) = parse(input);
    // level 0 = mundane の部屋そのもの
    let mut mats: HashMap<char, Mat> = rooms
        .iter()
        .map(|(&k, r)| (k, mundane_matrix(&r.mundane)))
        .collect();
    // level k+1 = 再帰テンプレートに level k を詰めたもの。初期地図はすでに level 1。
    for _ in 0..=expansions {
        mats = rooms
            .iter()
            .map(|(&k, r)| (k, combine(&r.recursive, &mats)))
            .collect();
    }
    let d = mats[&'T'][0][1];
    assert!(d < INF, "no path");
    d
}

fn part1(input: &str) -> u64 {
    solve(input, 8)
}

/// 最終日の Part 2 は計算不要: 他の 23 個の星がそろっていれば
/// 「Deliver The Supplies」ボタン (answer=0 の送信) で星がもらえる。
fn part2(_input: &str) -> u64 {
    0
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

    const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn example_no_expansion() {
        assert_eq!(solve(EXAMPLE, 0), 40);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 19472200);
    }
}
