use std::collections::VecDeque;
use std::env;
use std::fs;

fn parse(input: &str) -> (Vec<Vec<u8>>, usize, usize, usize, usize) {
    let lines: Vec<&str> = input
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty())
        .collect();

    let h = lines.len();
    assert!(h > 0, "empty input");
    let w = lines[0].len();
    assert!(w > 0, "empty rows");

    let grid: Vec<Vec<u8>> = lines
        .iter()
        .map(|l| {
            assert_eq!(l.len(), w, "non-rectangular grid");
            l.as_bytes().to_vec()
        })
        .collect();

    let mut sr = None;
    let mut sc = None;
    for (r, row) in grid.iter().enumerate() {
        if let Some(c) = row.iter().position(|&ch| ch == b'S') {
            sr = Some(r);
            sc = Some(c);
            break;
        }
    }
    let (sr, sc) = (sr.expect("no S found"), sc.unwrap());
    (grid, h, w, sr, sc)
}

/// Part 1: classical beams (beams can merge). Count how many splits happen.
fn solve_part1(grid: &[Vec<u8>], h: usize, w: usize, sr: usize, sc: usize) -> u64 {
    if sr + 1 >= h {
        return 0;
    }

    let mut active: Vec<usize> = vec![sc];
    let mut splits: u64 = 0;

    for r in (sr + 1)..h {
        let mut processed = vec![false; w];
        let mut next_active = vec![false; w];
        let mut stack: Vec<isize> = active.iter().map(|&c| c as isize).collect();

        while let Some(col) = stack.pop() {
            if col < 0 || col >= w as isize {
                continue;
            }
            let c = col as usize;
            if processed[c] {
                continue;
            }
            processed[c] = true;

            if grid[r][c] == b'^' {
                splits += 1;
                stack.push(col - 1);
                stack.push(col + 1);
            } else {
                next_active[c] = true;
            }
        }

        active.clear();
        active.extend(next_active.iter().enumerate().filter_map(|(i, &v)| v.then_some(i)));
    }

    splits
}

/// Part 2: quantum particle, many-worlds. Count how many timelines exit the manifold.
/// Uses u128; if you ever hit overflow, switch counters to BigInt/BigUint.
fn solve_part2(grid: &[Vec<u8>], h: usize, w: usize, sr: usize, sc: usize) -> u128 {
    if sr + 1 >= h {
        return 0;
    }

    let mut counts = vec![0u128; w];
    counts[sc] = 1;

    let mut exited: u128 = 0;

    for r in (sr + 1)..h {
        // pending = timelines currently "at" this row (including emissions that land on this row)
        let mut pending = counts.clone();
        let mut inq = vec![false; w];
        let mut q = VecDeque::<usize>::new();

        for i in 0..w {
            if pending[i] != 0 {
                q.push_back(i);
                inq[i] = true;
            }
        }

        let mut next_counts = vec![0u128; w];

        while let Some(c) = q.pop_front() {
            inq[c] = false;

            let amt = pending[c];
            if amt == 0 {
                continue;
            }
            pending[c] = 0;

            if grid[r][c] == b'^' {
                // branch left
                if c == 0 {
                    exited = exited.checked_add(amt).expect("u128 overflow (exited)");
                } else {
                    let nc = c - 1;
                    pending[nc] = pending[nc].checked_add(amt).expect("u128 overflow (pending)");
                    if !inq[nc] {
                        q.push_back(nc);
                        inq[nc] = true;
                    }
                }
                // branch right
                if c + 1 >= w {
                    exited = exited.checked_add(amt).expect("u128 overflow (exited)");
                } else {
                    let nc = c + 1;
                    pending[nc] = pending[nc].checked_add(amt).expect("u128 overflow (pending)");
                    if !inq[nc] {
                        q.push_back(nc);
                        inq[nc] = true;
                    }
                }
            } else {
                // empty space: go down (or exit at bottom if last row)
                if r + 1 >= h {
                    exited = exited.checked_add(amt).expect("u128 overflow (exited)");
                } else {
                    next_counts[c] =
                        next_counts[c].checked_add(amt).expect("u128 overflow (next)");
                }
            }
        }

        counts = next_counts;
    }

    exited
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day07.txt".to_string());
    let input = fs::read_to_string(&path).expect("failed to read input file");

    let (grid, h, w, sr, sc) = parse(&input);

    let p1 = solve_part1(&grid, h, w, sr, sc);
    let p2 = solve_part2(&grid, h, w, sr, sc);

    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1_is_21_and_part2_is_40() {
        let sample = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............
";
        let (grid, h, w, sr, sc) = parse(sample);
        assert_eq!(solve_part1(&grid, h, w, sr, sc), 21);
        assert_eq!(solve_part2(&grid, h, w, sr, sc), 40);
    }
}
