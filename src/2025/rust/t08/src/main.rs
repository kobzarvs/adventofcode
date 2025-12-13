use std::collections::HashMap;
use std::cmp::Ordering;
use std::env;
use std::fs;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    dist: u64,   // squared distance
    a: usize,
    b: usize,
}

impl Eq for Edge {}
impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.dist == other.dist && self.a == other.a && self.b == other.b
    }
}
impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        // Asc sorting later; here we just define total order
        self.dist
            .cmp(&other.dist)
            .then_with(|| self.a.cmp(&other.a))
            .then_with(|| self.b.cmp(&other.b))
    }
}
impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct DSU {
    parent: Vec<usize>,
    size: Vec<u32>,
}

impl DSU {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }
}

fn parse_points(text: &str) -> Vec<Point> {
    let mut pts = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut it = line.split(',');
        let x: i64 = it.next().unwrap().parse().unwrap();
        let y: i64 = it.next().unwrap().parse().unwrap();
        let z: i64 = it.next().unwrap().parse().unwrap();
        pts.push(Point { x, y, z });
    }
    pts
}

fn sq_dist(a: Point, b: Point) -> u64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;

    // i128 чтобы не словить переполнение на умножении
    let d = (dx as i128) * (dx as i128)
        + (dy as i128) * (dy as i128)
        + (dz as i128) * (dz as i128);

    debug_assert!(d >= 0 && d <= u64::MAX as i128);
    d as u64
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "day08.txt".to_string());
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read '{}': {e}", path));

    let pts = parse_points(&text);
    let n = pts.len();
    if n < 3 {
        panic!("need at least 3 points");
    }

    // Полный список рёбер: для n=1000 это 499_500 — нормально.
    let mut edges: Vec<Edge> = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in (i + 1)..n {
            edges.push(Edge {
                dist: sq_dist(pts[i], pts[j]),
                a: i,
                b: j,
            });
        }
    }

    // Сортируем по расстоянию (возрастающе)
    edges.sort_unstable_by(|e1, e2| e1.cmp(e2));

    // ---------- Part 1 ----------
    // Берём 1000 самых коротких рёбер и "пытаемся соединить" (DSU сам игнорит уже-соединённые компоненты).
    let k = 1000usize;
    let mut dsu1 = DSU::new(n);
    for e in edges.iter().take(k.min(edges.len())) {
        dsu1.union(e.a, e.b);
    }

    let mut comp_sizes: HashMap<usize, u32> = HashMap::new();
    for i in 0..n {
        let r = dsu1.find(i);
        *comp_sizes.entry(r).or_insert(0) += 1;
    }
    let mut sizes: Vec<u32> = comp_sizes.into_values().collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let part1: u64 = sizes[0] as u64 * sizes[1] as u64 * sizes[2] as u64;

    // ---------- Part 2 ----------
    // Идём по рёбрам по возрастанию: как только сделали n-1 успешных union — всё связано.
    let mut dsu2 = DSU::new(n);
    let mut merges = 0usize;
    let mut last_edge: Option<Edge> = None;

    for &e in &edges {
        if dsu2.union(e.a, e.b) {
            merges += 1;
            last_edge = Some(e);
            if merges == n - 1 {
                break;
            }
        }
    }

    let e = last_edge.expect("graph should become connected");
    let part2: i128 = (pts[e.a].x as i128) * (pts[e.b].x as i128);

    println!("part1: {part1}");
    println!("part2: {part2}");
}
