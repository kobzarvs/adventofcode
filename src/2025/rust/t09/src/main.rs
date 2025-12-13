use std::{cmp::{min, max}, env, fs};

#[derive(Clone, Copy, Debug)]
enum Edge {
    // For both variants: a <= b always.
    V { x: i64, y1: i64, y2: i64 }, // vertical segment x=const, y in [y1..y2]
    H { y: i64, x1: i64, x2: i64 }, // horizontal segment y=const, x in [x1..x2]
}

fn build_edges(pts: &[(i64, i64)]) -> Vec<Edge> {
    let n = pts.len();
    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % n];
        if x1 == x2 {
            edges.push(Edge::V { x: x1, y1: min(y1, y2), y2: max(y1, y2) });
        } else if y1 == y2 {
            edges.push(Edge::H { y: y1, x1: min(x1, x2), x2: max(x1, x2) });
        } else {
            panic!("Non-orthogonal edge between {:?} and {:?}", pts[i], pts[(i + 1) % n]);
        }
    }
    edges
}

/// Point-in-polygon for an orthogonal (axis-aligned) polygon, inclusive of boundary.
/// Uses ray casting to +infinity on X; vertical edges participate in crossings, with a half-open rule.
fn contains_point(px: i64, py: i64, edges: &[Edge]) -> bool {
    let mut inside = false;

    for &e in edges {
        match e {
            Edge::V { x, y1, y2 } => {
                // On-edge check (inclusive)
                if px == x && y1 <= py && py <= y2 {
                    return true;
                }
                // Crossing check: half-open on upper end [y1, y2)
                if y1 <= py && py < y2 && x > px {
                    inside = !inside;
                }
            }
            Edge::H { y, x1, x2 } => {
                // On-edge check (inclusive)
                if py == y && x1 <= px && px <= x2 {
                    return true;
                }
                // Horizontal edges do not contribute to crossings in this scheme.
            }
        }
    }

    inside
}

/// True if polygon boundary has any point strictly inside the open interior of the rectangle.
fn edge_hits_rect_interior(e: Edge, xmin: i64, xmax: i64, ymin: i64, ymax: i64) -> bool {
    match e {
        Edge::V { x, y1, y2 } => {
            if xmin < x && x < xmax {
                max(y1, ymin) < min(y2, ymax)
            } else {
                false
            }
        }
        Edge::H { y, x1, x2 } => {
            if ymin < y && y < ymax {
                max(x1, xmin) < min(x2, xmax)
            } else {
                false
            }
        }
    }
}

/// Rectangle is valid for Part Two if:
/// 1) all 4 corners are inside-or-on-boundary of polygon,
/// 2) polygon boundary does not pass through rectangle's open interior.
fn rect_inside_polygon(xmin: i64, xmax: i64, ymin: i64, ymax: i64, edges: &[Edge]) -> bool {
    // Corners must be inside (or on boundary).
    let corners = [(xmin, ymin), (xmin, ymax), (xmax, ymin), (xmax, ymax)];
    for (cx, cy) in corners {
        if !contains_point(cx, cy, edges) {
            return false;
        }
    }

    // Boundary must not cut through the rectangle interior.
    for &e in edges {
        if edge_hits_rect_interior(e, xmin, xmax, ymin, ymax) {
            return false;
        }
    }

    true
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day09.txt".to_string());
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read file '{path}': {e}"));

    // Parse red points (in order!)
    let mut pts: Vec<(i64, i64)> = Vec::new();
    for (lineno, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let (a, b) = line
            .split_once(',')
            .unwrap_or_else(|| panic!("Bad line {}: expected 'x,y', got: {line}", lineno + 1));
        let x: i64 = a.trim().parse().unwrap_or_else(|_| panic!("Bad x on line {}", lineno + 1));
        let y: i64 = b.trim().parse().unwrap_or_else(|_| panic!("Bad y on line {}", lineno + 1));
        pts.push((x, y));
    }

    let n = pts.len();
    if n < 2 {
        println!("Part 1: 0");
        println!("Part 2: 0");
        return;
    }

    let edges = build_edges(&pts);

    // Part 1: maximum inclusive area over any pair of red points.
    let mut best1: u128 = 0;
    for i in 0..n {
        let (x1, y1) = pts[i];
        for j in (i + 1)..n {
            let (x2, y2) = pts[j];
            let dx = (x1 - x2).abs() as u128;
            let dy = (y1 - y2).abs() as u128;
            let area = (dx + 1) * (dy + 1);
            if area > best1 {
                best1 = area;
            }
        }
    }

    // Part 2: same, but rectangle must be entirely inside red+green region (polygon fill).
    let mut best2: u128 = 0;
    for i in 0..n {
        let (x1, y1) = pts[i];
        for j in (i + 1)..n {
            let (x2, y2) = pts[j];

            let xmin = min(x1, x2);
            let xmax = max(x1, x2);
            let ymin = min(y1, y2);
            let ymax = max(y1, y2);

            if rect_inside_polygon(xmin, xmax, ymin, ymax, &edges) {
                let area = ((xmax - xmin).abs() as u128 + 1) * ((ymax - ymin).abs() as u128 + 1);
                if area > best2 {
                    best2 = area;
                }
            }
        }
    }

    println!("Part 1: {best1}");
    println!("Part 2: {best2}");
}
