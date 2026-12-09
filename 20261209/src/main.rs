//! Advent of Code 2026 Day 9: Peaceful Parlor
//!
//! 実行: `cargo run --release -p day20261209 -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

/// 方向ビット: 上・右・下・左
const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const DIRS: [(u8, isize, isize, u8); 4] = [
    (UP, -1, 0, DOWN),
    (RIGHT, 0, 1, LEFT),
    (DOWN, 1, 0, UP),
    (LEFT, 0, -1, RIGHT),
];

/// 6 種類のトレース: (文字, 接続方向マスク, 基本印刷時間)
const SHAPES: [(u8, u8, u64); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];
const ALL: u8 = 0b11_1111;

/// 各マスの候補集合 (SHAPES の添字のビット集合)。障害物は `None`。
type Grid = Vec<Vec<Option<u8>>>;

fn parse(input: &str) -> Grid {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.bytes()
                .map(|c| match c {
                    b'#' => None,
                    b'.' => Some(ALL),
                    _ => Some(
                        1 << SHAPES
                            .iter()
                            .position(|s| s.0 == c)
                            .unwrap_or_else(|| panic!("bad tile {}", c as char)),
                    ),
                })
                .collect()
        })
        .collect()
}

/// 候補集合 `dom` のうち、方向 `dir` に「繋がる/繋がらない」がありうるか。
/// 戻り値: bit0 = 繋がらない形がある, bit1 = 繋がる形がある
fn edge_options(dom: u8, dir: u8) -> u8 {
    let mut r = 0;
    for (i, s) in SHAPES.iter().enumerate() {
        if dom >> i & 1 == 1 {
            r |= if s.1 & dir != 0 { 2 } else { 1 };
        }
    }
    r
}

/// 弧整合 (arc consistency) を不動点まで回して候補を絞り込む。
fn propagate(g: &mut Grid) {
    let h = g.len() as isize;
    let w = g[0].len() as isize;
    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..h {
            for c in 0..w {
                let Some(mut dom) = g[r as usize][c as usize] else {
                    continue;
                };
                for &(d, dr, dc, opp) in &DIRS {
                    let (nr, nc) = (r + dr, c + dc);
                    // 隣が盤外・障害物なら「繋がらない」のみ許される
                    let allowed = if nr < 0 || nc < 0 || nr >= h || nc >= w {
                        1
                    } else {
                        match g[nr as usize][nc as usize] {
                            None => 1,
                            Some(nd) => edge_options(nd, opp),
                        }
                    };
                    let mut nd = 0;
                    for (i, s) in SHAPES.iter().enumerate() {
                        if dom >> i & 1 == 1 {
                            let need = if s.1 & d != 0 { 2 } else { 1 };
                            if allowed & need != 0 {
                                nd |= 1 << i;
                            }
                        }
                    }
                    // 矛盾 (空集合) になったら絞り込まない
                    if nd != 0 {
                        dom = nd;
                    }
                }
                if Some(dom) != g[r as usize][c as usize] {
                    g[r as usize][c as usize] = Some(dom);
                    changed = true;
                }
            }
        }
    }
}

fn total_time(g: &Grid) -> u64 {
    let mut sum = 0;
    for (r, row) in g.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            if let Some(dom) = *cell {
                if dom.count_ones() == 1 {
                    let base = SHAPES[dom.trailing_zeros() as usize].2;
                    sum += base * (1 + r as u64 + 1000 * c as u64);
                }
            }
        }
    }
    sum
}

#[allow(dead_code)]
fn render(g: &Grid) -> String {
    g.iter()
        .map(|row| {
            row.iter()
                .map(|cell| match cell {
                    None => '#',
                    Some(d) if d.count_ones() == 1 => SHAPES[d.trailing_zeros() as usize].0 as char,
                    _ => '.',
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn part1(input: &str) -> u64 {
    let mut g = parse(input);
    propagate(&mut g);
    total_time(&g)
}

/// 厳密版の弧整合 (ワークリスト)。候補が空になったら `false`。
fn ac_strict(g: &mut Grid, queue: &mut Vec<(usize, usize)>) -> bool {
    let h = g.len() as isize;
    let w = g[0].len() as isize;
    while let Some((r, c)) = queue.pop() {
        let Some(dom) = g[r][c] else { continue };
        let mut nd = dom;
        for &(d, dr, dc, opp) in &DIRS {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            let allowed = if nr < 0 || nc < 0 || nr >= h || nc >= w {
                1
            } else {
                match g[nr as usize][nc as usize] {
                    None => 1,
                    Some(x) => edge_options(x, opp),
                }
            };
            for (i, s) in SHAPES.iter().enumerate() {
                let need = if s.1 & d != 0 { 2 } else { 1 };
                if allowed & need == 0 {
                    nd &= !(1 << i);
                }
            }
        }
        if nd == 0 {
            return false;
        }
        if nd != dom {
            g[r][c] = Some(nd);
            for &(_, dr, dc, _) in &DIRS {
                let (nr, nc) = (r as isize + dr, c as isize + dc);
                if nr >= 0 && nc >= 0 && nr < h && nc < w {
                    queue.push((nr as usize, nc as usize));
                }
            }
        }
    }
    true
}

fn find(p: &mut [usize], mut x: usize) -> usize {
    while p[x] != x {
        p[x] = p[p[x]];
        x = p[x];
    }
    x
}

/// 確定辺 (両端が必ず繋がる辺) で連結成分を作り、
/// 全体でない閉路ができていれば矛盾、
/// 鎖の両端が隣接していればその辺を禁止する (小さな閉路の防止)。
fn loop_check(g: &mut Grid, queue: &mut Vec<(usize, usize)>) -> bool {
    let h = g.len();
    let w = g[0].len();
    let n = h * w;
    let total = g.iter().flatten().filter(|c| c.is_some()).count();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = vec![1usize; n];
    let mut deg = vec![0u8; n];
    // 確定辺: 右と下だけ見る
    for (r, row) in g.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let Some(dom) = *cell else { continue };
            for &(d, dr, dc) in &[(RIGHT, 0usize, 1usize), (DOWN, 1, 0)] {
                if edge_options(dom, d) != 2 {
                    continue;
                }
                let (nr, nc) = (r + dr, c + dc);
                let (a, b) = (r * w + c, nr * w + nc);
                deg[a] += 1;
                deg[b] += 1;
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra == rb {
                    // 閉路ができた
                    if size[ra] != total {
                        return false;
                    }
                } else {
                    parent[ra] = rb;
                    size[rb] += size[ra];
                }
            }
        }
    }
    // 各成分の端点 (確定次数 1) を集める
    let mut ends: std::collections::HashMap<usize, Vec<usize>> = Default::default();
    for (v, &dv) in deg.iter().enumerate() {
        if dv == 1 {
            let root = find(&mut parent, v);
            ends.entry(root).or_default().push(v);
        }
    }
    for (root, e) in ends {
        if e.len() != 2 || size[root] == total {
            continue;
        }
        let (a, b) = (e[0], e[1]);
        let (ar, ac) = (a / w, a % w);
        let (br, bc) = (b / w, b % w);
        if ar.abs_diff(br) + ac.abs_diff(bc) != 1 {
            continue;
        }
        // a から b 方向に繋がる形を除く
        let d = if br + 1 == ar {
            UP
        } else if br == ar + 1 {
            DOWN
        } else if bc + 1 == ac {
            LEFT
        } else {
            RIGHT
        };
        let dom = g[ar][ac].unwrap();
        let mut nd = dom;
        for (i, s) in SHAPES.iter().enumerate() {
            if s.1 & d != 0 {
                nd &= !(1 << i);
            }
        }
        if nd == 0 {
            return false;
        }
        if nd != dom {
            g[ar][ac] = Some(nd);
            queue.push((ar, ac));
            queue.push((br, bc));
        }
    }
    true
}

fn propagate_strict(g: &mut Grid, mut queue: Vec<(usize, usize)>) -> bool {
    loop {
        if !ac_strict(g, &mut queue) {
            return false;
        }
        if !loop_check(g, &mut queue) {
            return false;
        }
        if queue.is_empty() {
            return true;
        }
    }
}

/// 伝播 + 深さ優先探索で、全マスを通る 1 本の閉路を求める。
fn solve_loop(g: Grid, queue: Vec<(usize, usize)>, nodes: &mut u64) -> Option<Grid> {
    *nodes += 1;
    let mut g = g;
    if !propagate_strict(&mut g, queue) {
        return None;
    }
    // 候補が最少 (2 以上) のマスを選ぶ
    let mut best: Option<(u32, usize, usize)> = None;
    for (r, row) in g.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            if let Some(d) = *cell {
                let k = d.count_ones();
                if k > 1 && best.is_none_or(|b| k < b.0) {
                    best = Some((k, r, c));
                }
            }
        }
    }
    let Some((_, r, c)) = best else {
        return Some(g);
    };
    let dom = g[r][c].unwrap();
    for i in 0..SHAPES.len() {
        if dom >> i & 1 == 1 {
            let mut g2 = g.clone();
            g2[r][c] = Some(1 << i);
            let q = vec![(r, c)];
            let q = q
                .into_iter()
                .chain(neighbors(&g2, r, c))
                .collect::<Vec<_>>();
            if let Some(sol) = solve_loop(g2, q, nodes) {
                return Some(sol);
            }
        }
    }
    None
}

fn neighbors(g: &Grid, r: usize, c: usize) -> Vec<(usize, usize)> {
    let (h, w) = (g.len() as isize, g[0].len() as isize);
    DIRS.iter()
        .filter_map(|&(_, dr, dc, _)| {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            (nr >= 0 && nc >= 0 && nr < h && nc < w).then_some((nr as usize, nc as usize))
        })
        .collect()
}

fn part2(input: &str) -> u64 {
    let g = parse(input);
    let all: Vec<(usize, usize)> = (0..g.len())
        .flat_map(|r| (0..g[0].len()).map(move |c| (r, c)))
        .collect();
    let mut nodes = 0;
    let sol = solve_loop(g, all, &mut nodes).expect("no single loop");
    if env::var_os("AOC_DEBUG").is_some() {
        eprintln!("search nodes: {nodes}");
    }
    total_time(&sol)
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

    const EX1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const EX2: &str = "F-7\n|#|\nL-J\n";
    const EX3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn example_part1() {
        let mut g = parse(EX1);
        propagate(&mut g);
        assert_eq!(render(&g), "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
        assert_eq!(part1(EX1), 290521);
        assert_eq!(part1(EX2), 50104);
        let mut g = parse(EX3);
        propagate(&mut g);
        assert_eq!(
            render(&g),
            "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J"
        );
        assert_eq!(part1(EX3), 1853455);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EX1), 662985);
        assert_eq!(part2(EX3), 2663193);
    }
}
