use std::{env, fs};

fn max_number_k(line: &str, k: usize) -> u128 {
    let s = line.trim();
    let bytes = s.as_bytes();
    let n = bytes.len();
    assert!(n >= k, "Bank line too short for k={k}: {s}");
    assert!(
        bytes.iter().all(|c| c.is_ascii_digit()),
        "Non-digit characters in line: {s}"
    );

    // We must pick k digits in order => remove (n-k) digits to maximize the remaining number.
    let mut remove = n - k;
    let mut stack: Vec<u8> = Vec::with_capacity(n);

    for &b in bytes {
        let d = b - b'0';
        while remove > 0 {
            if let Some(&last) = stack.last()
                && last < d {
                    stack.pop();
                    remove -= 1;
                    continue;
                }
            break;
        }
        stack.push(d);
    }

    // If we still need to remove digits, remove from the end (least significant).
    if remove > 0 {
        let new_len = stack.len().saturating_sub(remove);
        stack.truncate(new_len);
    }

    // Ensure exactly k digits.
    if stack.len() > k {
        stack.truncate(k);
    }
    assert!(stack.len() == k, "Internal error: expected {k} digits, got {}", stack.len());

    // Convert digits to number (k=12 fits u128 comfortably).
    let mut val: u128 = 0;
    for d in stack {
        val = val * 10 + d as u128;
    }
    val
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day03.txt".to_string());
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("Failed to read '{path}': {e}");
    });

    let mut sum_part1: u128 = 0;
    let mut sum_part2: u128 = 0;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        sum_part1 += max_number_k(line, 2);
        sum_part2 += max_number_k(line, 12);
    }

    println!("part1: {sum_part1}");
    println!("part2: {sum_part2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1_and_part2() {
        let input = [
            "987654321111111",
            "811111111111119",
            "234234234234278",
            "818181911112111",
        ];

        let p1: u128 = input.iter().map(|s| max_number_k(s, 2)).sum();
        assert_eq!(p1, 357);

        let p2: u128 = input.iter().map(|s| max_number_k(s, 12)).sum();
        assert_eq!(p2, 3121910778619u128);
    }
}
