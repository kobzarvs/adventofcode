use std::{env, fs};

type Interval = (u64, u64);

fn parse_input(text: &str) -> (Vec<Interval>, Vec<u64>) {
    let mut ranges: Vec<Interval> = Vec::new();
    let mut ids: Vec<u64> = Vec::new();

    let mut in_ids = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            in_ids = true;
            continue;
        }

        if !in_ids {
            let (a, b) = line
                .split_once('-')
                .unwrap_or_else(|| panic!("Bad range line: {line}"));
            let start: u64 = a.parse().unwrap_or_else(|_| panic!("Bad number in: {line}"));
            let end: u64 = b.parse().unwrap_or_else(|_| panic!("Bad number in: {line}"));
            let (start, end) = if start <= end { (start, end) } else { (end, start) };
            ranges.push((start, end));
        } else {
            let id: u64 = line.parse().unwrap_or_else(|_| panic!("Bad id line: {line}"));
            ids.push(id);
        }
    }

    (ranges, ids)
}

fn merge_ranges(mut ranges: Vec<Interval>) -> Vec<Interval> {
    ranges.sort_unstable_by_key(|&(s, _)| s);

    let mut merged: Vec<Interval> = Vec::new();
    for (s, e) in ranges {
        if merged.is_empty() {
            merged.push((s, e));
            continue;
        }
        let last_idx = merged.len() - 1;
        let (ms, me) = merged[last_idx];
        if s <= me.saturating_add(1) {
            // overlap or touch
            let new_end = me.max(e);
            merged[last_idx] = (ms, new_end);
        } else {
            merged.push((s, e));
        }
    }
    merged
}

fn is_fresh(merged: &[Interval], id: u64) -> bool {
    // Find first interval with start > id, then check previous.
    let mut lo = 0usize;
    let mut hi = merged.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if merged[mid].0 <= id {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        return false;
    }
    let (s, e) = merged[lo - 1];
    s <= id && id <= e
}

fn count_all_fresh_ids(merged: &[Interval]) -> u128 {
    // Part Two: sum of sizes of merged inclusive intervals
    merged
        .iter()
        .map(|&(s, e)| (e as u128) - (s as u128) + 1u128)
        .sum()
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day05.txt".to_string());
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("Cannot read {path}: {e}"));

    let (ranges, ids) = parse_input(&text);
    let merged = merge_ranges(ranges);

    // Part One
    let fresh_count: u64 = ids.into_iter().filter(|&id| is_fresh(&merged, id)).count() as u64;

    // Part Two
    let all_fresh_ids = count_all_fresh_ids(&merged);

    println!("{fresh_count}");
    println!("{all_fresh_ids}");
}
