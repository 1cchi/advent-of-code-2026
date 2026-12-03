//! Advent of Code 2026 Day 3
//!
//! 実行: `cargo run --release -p day20261203 -- [1|2] [input path]`

use std::{env, fs, path::PathBuf};

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().bytes().map(|b| b == b'#').collect())
        .collect()
}

/// 上辺の 2 本の木 (r, c1), (r, c2) を選ぶと一辺 d = c2 - c1 が決まり、
/// 下辺 (r + d, c1), (r + d, c2) の 2 点を調べるだけで正方形か判定できる。O(H·W²)
fn part1(input: &str) -> u64 {
    let g = parse(input);
    let h = g.len();
    let mut count = 0;
    for r in 0..h {
        let w = g[r].len();
        for c1 in 0..w {
            if !g[r][c1] {
                continue;
            }
            for c2 in c1 + 1..w {
                let d = c2 - c1;
                if g[r][c2]
                    && r + d < h
                    && g[r + d].get(c1) == Some(&true)
                    && g[r + d].get(c2) == Some(&true)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// 任意の 2 本の木 p→q を辺ベクトル v = (dr, dc) とみなし、v を 90° 回した
/// u = (dc, -dr) だけずらした p+u, q+u に木があれば正方形。
/// 正方形 1 つは 4 本の有向辺 (同じ回転向き) から 1 回ずつ数えられるので 4 で割る。O(N²)
fn part2(input: &str) -> u64 {
    let g = parse(input);
    let trees: Vec<(i64, i64)> = g
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, &t)| t)
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();
    let at = |r: i64, c: i64| -> bool {
        r >= 0
            && c >= 0
            && g.get(r as usize)
                .and_then(|row| row.get(c as usize))
                .copied()
                .unwrap_or(false)
    };
    let mut count = 0u64;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            let (ur, uc) = (dc, -dr);
            if at(r1 + ur, c1 + uc) && at(r2 + ur, c2 + uc) {
                count += 1;
            }
        }
    }
    count / 4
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

    #[test]
    fn example_part1() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#\n"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n.....\n"), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n.....\n"), 1);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#\n"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#\n"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##.\n"), 2);
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####\n"), 30);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#\n"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#.\n"), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#..\n"), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n"),
            1
        );
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"),
            6
        );
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
        assert_eq!(part2(&"#######\n".repeat(7)), 196);
    }
}
