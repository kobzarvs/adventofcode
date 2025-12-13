use std::fs;

fn main() {
    let input = fs::read_to_string("day12.txt").expect("read day12.txt");
    let lines: Vec<&str> = input.lines().collect();

    let mut cells = [0usize; 6];
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() { i += 1; continue; }
        if line.contains('x') && line.contains(':') { break; } // regions start

        // "<idx>:"
        let idx: usize = line.trim_end_matches(':').parse().unwrap();
        let a = lines[i + 1];
        let b = lines[i + 2];
        let c = lines[i + 3];
        cells[idx] = a.matches('#').count() + b.matches('#').count() + c.matches('#').count();
        i += 4;
    }

    let mut ok = 0usize;
    for &line in &lines[i..] {
        let line = line.trim();
        if line.is_empty() { continue; }

        // "WxH: n0 n1 n2 n3 n4 n5"
        let (wh, rest) = line.split_once(':').unwrap();
        let (w_str, h_str) = wh.split_once('x').unwrap();
        let w: usize = w_str.parse().unwrap();
        let h: usize = h_str.parse().unwrap();

        let nums: Vec<usize> = rest.split_whitespace().map(|x| x.parse().unwrap()).collect();
        assert!(nums.len() == 6);

        let need: usize = nums.iter().enumerate().map(|(k, &cnt)| cnt * cells[k]).sum();
        if need <= w * h {
            ok += 1;
        }
    }

    println!("{ok}");
}
