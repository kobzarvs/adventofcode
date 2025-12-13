use itertools::Itertools;
use std::fs;

use good_lp::{constraint, variable, variables, Expression, SolverModel, Solution};
use good_lp::solvers::highs::highs;

fn parse_line(line: &str) -> (u32, Vec<u32>, Vec<i64>) {
    // Парсинг диаграммы [.##.] сразу в битовую маску
    let (target, n) = line
        .find('[')
        .and_then(|start| {
            line.find(']').map(|end| {
                let s = &line[start + 1..end];
                let mask = s
                    .chars()
                    .enumerate()
                    .filter(|&(_, c)| c == '#')
                    .fold(0u32, |acc, (i, _)| acc | (1 << i));
                (mask, s.len())
            })
        })
        .unwrap_or((0, 0));

    // Парсинг кнопок (0,3,4) (2) ...
    let buttons: Vec<u32> = line
        .match_indices('(')
        .filter_map(|(start, _)| {
            line[start..].find(')').map(|len| {
                line[start + 1..start + len]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<u32>().ok())
                    .filter(|&idx| (idx as usize) < n)
                    .fold(0u32, |acc, idx| acc | (1 << idx))
            })
        })
        .collect();

    // Парсинг joltage {3,5,4,7}
    let joltage: Vec<i64> = line
        .find('{')
        .and_then(|start| {
            line.find('}').map(|end| {
                line[start + 1..end]
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect()
            })
        })
        .unwrap_or_default();

    (target, buttons, joltage)
}

// ---------------- Part 1 (как было) ----------------

fn min_presses_part1(target: u32, buttons: &[u32]) -> u32 {
    (0..buttons.len())
        .powerset()
        .filter_map(|subset| {
            let mask = subset.iter().fold(0u32, |acc, &i| acc ^ buttons[i]);
            (mask == target).then_some(subset.len() as u32)
        })
        .min()
        .unwrap_or(0)
}

// ---------------- Part 2 (MILP via good_lp + HiGHS) ----------------

fn min_presses_part2(buttons: &[u32], joltage: &[i64]) -> i64 {
    let n = joltage.len();
    let m = buttons.len();
    if m == 0 || n == 0 {
        return 0;
    }

    // Верхние границы: x_i <= min(req[j]) по тем j, которые кнопка трогает.
    // Это сильно помогает MIP-решателю.
    let ub: Vec<i64> = buttons
        .iter()
        .map(|&btn| {
            (0..n)
                .filter(|&j| (btn >> j) & 1 == 1)
                .map(|j| joltage[j])
                .min()
                .unwrap_or(0)
        })
        .collect();

    // Переменные x_i: integer, 0..ub[i]
    let mut vars = variables!();
    let xs: Vec<_> = ub
        .iter()
        .enumerate()
        .map(|(i, &u)| {
            // good_lp оперирует f64 для границ, но это не "дробная математика" в смысле RREF —
            // solver решает MIP и обеспечивает целочисленность.
            vars.add(
                variable()
                    .integer()
                    .min(0.0)
                    .max(u as f64)
                    .name(format!("x{i}")),
            )
        })
        .collect();

    // objective: min sum x_i
    let objective = xs.iter().copied().fold(Expression::from(0.0), |acc, v| acc + v);

    let mut model = vars.minimise(objective).using(highs);

    // constraints: для каждого счётчика j
    // sum_{i affecting j} x_i == joltage[j]
    for j in 0..n {
        let expr = (0..m)
            .filter(|&i| ((buttons[i] >> j) & 1) == 1)
            .fold(Expression::from(0.0), |acc, i| acc + xs[i]);

        model = model.with(constraint!(expr == joltage[j] as f64));
    }

    let sol = model.solve().expect("MILP infeasible / solver failed");

    // Вытаскиваем решение, округляем, и проверяем в целых, что Ax == b
    let mut x_int: Vec<i64> = Vec::with_capacity(m);
    for v in &xs {
        let val = sol.value(*v);
        let xi = val.round() as i64; // должны быть целые (с допуском)
        if xi < 0 {
            panic!("solver returned negative xi (after round): {xi}");
        }
        x_int.push(xi);
    }

    // Жесткая проверка равенств в i64, чтобы никакая численная погрешность не проскочила
    for j in 0..n {
        let mut sum = 0i64;
        for i in 0..m {
            if ((buttons[i] >> j) & 1) == 1 {
                sum += x_int[i];
            }
        }
        if sum != joltage[j] {
            panic!(
                "MILP rounding mismatch at counter {j}: got {sum}, expected {}. x={:?}",
                joltage[j],
                x_int
            );
        }
    }

    x_int.iter().sum()
}

fn main() {
    let input = fs::read_to_string("day10.txt").expect("read day10.txt");

    let (total1, total2) = input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|line| {
            let (target, buttons, joltage) = parse_line(line);
            (
                min_presses_part1(target, &buttons),
                min_presses_part2(&buttons, &joltage),
            )
        })
        .fold((0u32, 0i64), |(a1, a2), (p1, p2)| (a1 + p1, a2 + p2));

    println!("part1: {total1}");
    println!("part2: {total2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let data = r#"
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"#;

        let (total1, total2): (u32, i64) = data
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|line| {
                let (target, buttons, joltage) = parse_line(line);
                (
                    min_presses_part1(target, &buttons),
                    min_presses_part2(&buttons, &joltage),
                )
            })
            .fold((0, 0), |(a1, a2), (p1, p2)| (a1 + p1, a2 + p2));

        assert_eq!(total1, 7);
        assert_eq!(total2, 33);
    }
}
