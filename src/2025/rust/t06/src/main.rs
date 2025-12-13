use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day06.txt".to_string());
    let which = env::args().nth(2).unwrap_or_else(|| "both".to_string());

    let input = fs::read_to_string(&path).expect("failed to read input file");

    let (rows, width) = to_padded_rows(&input);
    let segs = segments(&rows, width);

    let p1 = solve_part1(&rows, &segs);
    let p2 = solve_part2(&rows, &segs);

    match which.as_str() {
        "1" | "part1" => println!("{p1}"),
        "2" | "part2" => println!("{p2}"),
        _ => {
            println!("{p1}");
            println!("{p2}");
        }
    }
}

fn to_padded_rows(input: &str) -> (Vec<Vec<u8>>, usize) {
    let lines: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
    assert!(lines.len() >= 2, "need at least 2 lines: numbers + operators");

    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);

    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(lines.len());
    for l in lines {
        let mut row = l.as_bytes().to_vec();
        row.resize(width, b' ');
        rows.push(row);
    }
    (rows, width)
}

fn segments(rows: &[Vec<u8>], width: usize) -> Vec<(usize, usize)> {
    let mut is_sep = vec![false; width];
    for i in 0..width {
        if rows.iter().all(|r| r[i] == b' ') {
            is_sep[i] = true;
        }
    }

    let mut segs: Vec<(usize, usize)> = Vec::new(); // [start, end)
    let mut in_seg = false;
    let mut start = 0usize;

    for i in 0..width {
        if is_sep[i] {
            if in_seg {
                segs.push((start, i));
                in_seg = false;
            }
        } else if !in_seg {
            start = i;
            in_seg = true;
        }
    }
    if in_seg {
        segs.push((start, width));
    }

    segs
}

fn solve_part1(rows: &[Vec<u8>], segs: &[(usize, usize)]) -> u128 {
    let op_row = rows.last().expect("no op row");
    let num_rows = &rows[..rows.len() - 1];

    let mut total: u128 = 0;

    for &(a, b) in segs {
        let op = op_row[a..b]
            .iter()
            .copied()
            .find(|&c| c != b' ')
            .expect("segment without operator");

        let mut nums: Vec<u128> = Vec::new();
        for r in num_rows {
            let s = trim_spaces(&r[a..b]);
            if !s.is_empty() {
                nums.push(s.parse::<u128>().expect("bad number"));
            }
        }

        let val = match op {
            b'+' => nums.into_iter().sum(),
            b'*' => nums.into_iter().fold(1u128, |acc, x| acc * x),
            _ => panic!("unknown operator: {}", op as char),
        };

        total += val;
    }

    total
}

/// Part 2: читаем числа ПО КОЛОНКАМ справа-налево.
/// Важно: колонка с оператором тоже может содержать цифры => её НЕЛЬЗЯ выкидывать.
fn solve_part2(rows: &[Vec<u8>], segs: &[(usize, usize)]) -> u128 {
    let op_row = rows.last().expect("no op row");
    let num_rows = &rows[..rows.len() - 1];

    let mut total: u128 = 0;

    for &(a, b) in segs {
        // Оператор просто ищем в нижней строке сегмента; позиция не нужна.
        let mut op: Option<u8> = None;
        for j in a..b {
            let c = op_row[j];
            if c == b'+' || c == b'*' {
                op = Some(c);
                break;
            }
        }
        let op = op.expect("operator not found in segment");

        // Колонки справа-налево: в каждой колонке собираем цифры сверху-вниз.
        let mut nums: Vec<u128> = Vec::new();
        for j in (a..b).rev() {
            let mut x: u128 = 0;
            let mut has_any = false;

            for r in num_rows {
                let c = r[j];
                if (b'0'..=b'9').contains(&c) {
                    has_any = true;
                    x = x * 10 + (c - b'0') as u128;
                }
            }

            if has_any {
                nums.push(x);
            }
        }

        let val = match op {
            b'+' => nums.into_iter().sum(),
            b'*' => nums.into_iter().fold(1u128, |acc, x| acc * x),
            _ => unreachable!(),
        };

        total += val;
    }

    total
}

fn trim_spaces(slice: &[u8]) -> &str {
    let mut l = 0usize;
    let mut r = slice.len();

    while l < r && slice[l] == b' ' {
        l += 1;
    }
    while r > l && slice[r - 1] == b' ' {
        r -= 1;
    }
    std::str::from_utf8(&slice[l..r]).expect("non-utf8")
}
