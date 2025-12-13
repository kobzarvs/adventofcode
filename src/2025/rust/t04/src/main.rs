use std::{collections::VecDeque, env, fs};

fn parse_grid(text: &str) -> Vec<Vec<u8>> {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty())
        .collect();

    assert!(!lines.is_empty(), "Empty input");

    let w = lines[0].len();
    for (i, &l) in lines.iter().enumerate() {
        assert!(
            l.len() == w,
            "Non-rectangular grid: line {i} has len {}, expected {w}",
            l.len()
        );
        for &b in l.as_bytes() {
            assert!(b == b'.' || b == b'@', "Unexpected char in input");
        }
    }

    lines.into_iter().map(|l| l.as_bytes().to_vec()).collect()
}

#[inline]
fn neighbors8(y: isize, x: isize, h: isize, w: isize) -> impl Iterator<Item = (isize, isize)> {
    (-1..=1).flat_map(move |dy| {
        (-1..=1).filter_map(move |dx| {
            if dy == 0 && dx == 0 {
                return None;
            }
            let yy = y + dy;
            let xx = x + dx;
            if (0..h).contains(&yy) && (0..w).contains(&xx) {
                Some((yy, xx))
            } else {
                None
            }
        })
    })
}

/// Part 1: сколько '@' доступны в исходной сетке (соседей '@' < 4).
fn count_accessible_initial(grid: &[Vec<u8>]) -> u64 {
    let h = grid.len() as isize;
    let w = grid[0].len() as isize;

    let mut ans: u64 = 0;
    for y in 0..h {
        for x in 0..w {
            if grid[y as usize][x as usize] != b'@' {
                continue;
            }
            let mut neigh = 0u8;
            for (yy, xx) in neighbors8(y, x, h, w) {
                if grid[yy as usize][xx as usize] == b'@' {
                    neigh += 1;
                }
            }
            if neigh < 4 {
                ans += 1;
            }
        }
    }
    ans
}

/// Part 2: итеративно удаляем все доступные '@' (соседей '@' < 4) и считаем, сколько всего удалилось.
fn count_total_removable(mut grid: Vec<Vec<u8>>) -> u64 {
    let h = grid.len() as isize;
    let w = grid[0].len() as isize;

    // neighbor_count[y][x] = число соседей '@' (в текущем состоянии)
    let mut neighbor_count = vec![vec![0u8; w as usize]; h as usize];

    for y in 0..h {
        for x in 0..w {
            if grid[y as usize][x as usize] != b'@' {
                continue;
            }
            let mut c = 0u8;
            for (yy, xx) in neighbors8(y, x, h, w) {
                if grid[yy as usize][xx as usize] == b'@' {
                    c += 1;
                }
            }
            neighbor_count[y as usize][x as usize] = c;
        }
    }

    let mut q: VecDeque<(isize, isize)> = VecDeque::new();
    for y in 0..h {
        for x in 0..w {
            if grid[y as usize][x as usize] == b'@' && neighbor_count[y as usize][x as usize] < 4 {
                q.push_back((y, x));
            }
        }
    }

    let mut removed: u64 = 0;

    while let Some((y, x)) = q.pop_front() {
        // могло устареть: уже удалили или перестал быть '@'
        if grid[y as usize][x as usize] != b'@' {
            continue;
        }
        // если вдруг стал недоступным (теоретически при нашей динамике не обязан), пропустим
        if neighbor_count[y as usize][x as usize] >= 4 {
            continue;
        }

        // удаляем
        grid[y as usize][x as usize] = b'.';
        removed += 1;

        // всем соседям '@' уменьшаем счётчик, и если стало < 4 — в очередь
        for (yy, xx) in neighbors8(y, x, h, w) {
            if grid[yy as usize][xx as usize] == b'@' {
                let c = &mut neighbor_count[yy as usize][xx as usize];
                // было хотя бы 1, потому что (y,x) был '@' соседом
                *c = c.saturating_sub(1);
                if *c < 4 {
                    q.push_back((yy, xx));
                }
            }
        }
    }

    removed
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day04.txt".to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("Failed to read '{path}': {e}");
    });

    let grid = parse_grid(&input);

    let p1 = count_accessible_initial(&grid);
    let p2 = count_total_removable(grid);

    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1_part2() {
        let s = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";
        let g = parse_grid(s);
        assert_eq!(count_accessible_initial(&g), 13);
        assert_eq!(count_total_removable(g), 43);
    }
}
