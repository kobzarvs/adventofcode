use std::{
    cmp::{min, max},
    collections::{BTreeMap, BTreeSet, HashSet},
    env,
    fs,
    io::{self, Write},
    thread,
    time::Duration,
};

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

#[derive(Clone, Copy, Debug)]
struct OutsideWitness {
    point: (i64, i64),
    intersections: usize,
}

/// Rectangle is valid for Part Two if all points are inside-or-on-boundary of polygon.
/// Optimized: check corners + points adjacent to polygon edges that cross the rectangle.
#[allow(dead_code)]
fn rect_inside_polygon(xmin: i64, xmax: i64, ymin: i64, ymax: i64, edges: &[Edge]) -> bool {
    rect_check_with_witness(xmin, xmax, ymin, ymax, edges).is_ok()
}

fn rect_check_with_witness(
    xmin: i64,
    xmax: i64,
    ymin: i64,
    ymax: i64,
    edges: &[Edge],
) -> Result<(), OutsideWitness> {
    // 1. All 4 corners must be inside
    let corners = [(xmin, ymin), (xmin, ymax), (xmax, ymin), (xmax, ymax)];
    for (cx, cy) in corners {
        if !contains_point(cx, cy, edges) {
            return Err(OutsideWitness {
                point: (cx, cy),
                intersections: ray_intersections(cx, cy, edges).len(),
            });
        }
    }

    // 2. For each edge crossing the rectangle interior, check adjacent points
    for &e in edges {
        match e {
            Edge::V { x, y1, y2 } => {
                // Vertical edge inside rectangle (not on boundary)
                if xmin < x && x < xmax {
                    let seg_y1 = max(y1, ymin);
                    let seg_y2 = min(y2, ymax);
                    if seg_y1 < seg_y2 {
                        // Check points on both sides of the edge
                        let y_mid = (seg_y1 + seg_y2) / 2;
                        let left = (x - 1, y_mid);
                        let right = (x + 1, y_mid);
                        if !contains_point(left.0, left.1, edges) {
                            return Err(OutsideWitness {
                                point: left,
                                intersections: ray_intersections(left.0, left.1, edges).len(),
                            });
                        }
                        if !contains_point(right.0, right.1, edges) {
                            return Err(OutsideWitness {
                                point: right,
                                intersections: ray_intersections(right.0, right.1, edges).len(),
                            });
                        }
                    }
                }
            }
            Edge::H { y, x1, x2 } => {
                // Horizontal edge inside rectangle (not on boundary)
                if ymin < y && y < ymax {
                    let seg_x1 = max(x1, xmin);
                    let seg_x2 = min(x2, xmax);
                    if seg_x1 < seg_x2 {
                        // Check points on both sides of the edge
                        let x_mid = (seg_x1 + seg_x2) / 2;
                        let down = (x_mid, y - 1);
                        let up = (x_mid, y + 1);
                        if !contains_point(down.0, down.1, edges) {
                            return Err(OutsideWitness {
                                point: down,
                                intersections: ray_intersections(down.0, down.1, edges).len(),
                            });
                        }
                        if !contains_point(up.0, up.1, edges) {
                            return Err(OutsideWitness {
                                point: up,
                                intersections: ray_intersections(up.0, up.1, edges).len(),
                            });
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

const DEMO_DATASET: &str = "\
1,5
3,5
3,8
7,8
7,5
9,5
9,10
11,10
11,3
6,3
6,7
4,7
4,1
13,1
13,12
1,12
";

const CLEAR: &str = "\x1b[2J\x1b[H";
const EMPTY: &str = "⬜";
const VERTEX: &str = "🟥";
const BORDER: &str = "🟨";
const RECT: &str = "🟦";
const CURRENT: &str = "🔵";
const NEIGHBOR: &str = "🟠";
const RAY: &str = "➡️";
const INTERSECTION: &str = "❌";
const HOLE: &str = "⬛";
const INSIDE: &str = "✅";
const OUTSIDE: &str = "⛔";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillState {
    Unknown,
    Inside,
    Outside,
}

#[derive(Default)]
struct HoleIndex {
    rows: BTreeMap<i64, BTreeSet<i64>>,
}

impl HoleIndex {
    fn insert(&mut self, x: i64, y: i64) -> bool {
        self.rows.entry(y).or_default().insert(x)
    }

    fn intersects(&self, xmin: i64, xmax: i64, ymin: i64, ymax: i64) -> Option<(i64, i64)> {
        for (&y, row) in self.rows.range(ymin..=ymax) {
            if let Some(&x) = row.range(xmin..=xmax).next() {
                return Some((x, y));
            }
        }
        None
    }

    fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

struct DisplayConfig {
    min_x: i64,
    max_x: i64,
    min_y: i64,
    max_y: i64,
    display_max_x: i64,
    width: usize,
    height: usize,
}

impl DisplayConfig {
    fn new(points: &[(i64, i64)], extra_x: i64) -> Self {
        let min_x = points.iter().map(|(x, _)| *x).min().unwrap_or(0);
        let max_x = points.iter().map(|(x, _)| *x).max().unwrap_or(0);
        let min_y = points.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = points.iter().map(|(_, y)| *y).max().unwrap_or(0);
        let display_max_x = max_x + extra_x;
        let width = (display_max_x - min_x + 1) as usize;
        let height = (max_y - min_y + 1) as usize;

        Self {
            min_x,
            max_x,
            min_y,
            max_y,
            display_max_x,
            width,
            height,
        }
    }

    fn to_idx(&self, x: i64, y: i64) -> Option<(usize, usize)> {
        if x < self.min_x || x > self.display_max_x || y < self.min_y || y > self.max_y {
            return None;
        }
        let ix = (x - self.min_x) as usize;
        let iy = (y - self.min_y) as usize;
        Some((ix, iy))
    }
}

#[derive(Clone, Default)]
struct Overlays {
    rect: Vec<(i64, i64)>,
    ray: Vec<(i64, i64)>,
    intersections: Vec<(i64, i64)>,
    holes: Vec<(i64, i64)>,
    neighbors: Vec<(i64, i64)>,
    current: Option<(i64, i64)>,
}

impl Overlays {
    fn empty() -> Self {
        Self::default()
    }
}

#[derive(Clone, Debug)]
struct Config {
    animate: bool,
    speed_ms: u64,
    input_path: Option<String>,
}

fn print_help() {
    println!("Usage:");
    println!("  cargo run -- [input]                 # Part 1 + Part 2");
    println!("  cargo run -- --animate [--input file] [--speed ms]");
    println!("Defaults: input=day09.txt, animation speed=120ms per frame.");
}

fn parse_args() -> Config {
    let mut animate = false;
    let mut speed_ms: u64 = 120;
    let mut input_path: Option<String> = None;
    let mut args = env::args().skip(1).peekable();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--animate" | "animate" => animate = true,
            "--speed" => {
                let value = args.next().unwrap_or_else(|| panic!("--speed requires milliseconds"));
                speed_ms = value.parse().unwrap_or_else(|_| panic!("Bad --speed value: {value}"));
            }
            "--input" | "-i" => {
                let value = args.next().unwrap_or_else(|| panic!("--input requires a file path"));
                input_path = Some(value);
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            _ => {
                if input_path.is_none() {
                    input_path = Some(arg);
                } else {
                    panic!("Unexpected argument: {arg}");
                }
            }
        }
    }

    Config {
        animate,
        speed_ms,
        input_path,
    }
}

fn parse_points(text: &str) -> Vec<(i64, i64)> {
    let mut pts: Vec<(i64, i64)> = Vec::new();
    for (lineno, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (a, b) = line
            .split_once(',')
            .unwrap_or_else(|| panic!("Bad line {}: expected 'x,y', got: {line}", lineno + 1));
        let x: i64 = a.trim().parse().unwrap_or_else(|_| panic!("Bad x on line {}", lineno + 1));
        let y: i64 = b.trim().parse().unwrap_or_else(|_| panic!("Bad y on line {}", lineno + 1));
        pts.push((x, y));
    }
    pts
}

fn edge_points(edge: Edge) -> Vec<(i64, i64)> {
    match edge {
        Edge::V { x, y1, y2 } => (y1..=y2).map(|y| (x, y)).collect(),
        Edge::H { y, x1, x2 } => (x1..=x2).map(|x| (x, y)).collect(),
    }
}

fn edge_path_between(p1: (i64, i64), p2: (i64, i64)) -> Vec<(i64, i64)> {
    let (x1, y1) = p1;
    let (x2, y2) = p2;
    if x1 == x2 {
        let step = if y1 <= y2 { 1 } else { -1 };
        let mut y = y1;
        let mut out = Vec::new();
        loop {
            out.push((x1, y));
            if y == y2 {
                break;
            }
            y += step;
        }
        out
    } else if y1 == y2 {
        let step = if x1 <= x2 { 1 } else { -1 };
        let mut x = x1;
        let mut out = Vec::new();
        loop {
            out.push((x, y1));
            if x == x2 {
                break;
            }
            x += step;
        }
        out
    } else {
        panic!("Non-orthogonal edge between {:?} and {:?}", p1, p2);
    }
}

fn build_boundary(edges: &[Edge]) -> HashSet<(i64, i64)> {
    let mut boundary = HashSet::new();
    for &edge in edges {
        for p in edge_points(edge) {
            boundary.insert(p);
        }
    }
    boundary
}

fn rect_cells(xmin: i64, xmax: i64, ymin: i64, ymax: i64) -> Vec<(i64, i64)> {
    let mut cells = Vec::new();
    for y in ymin..=ymax {
        for x in xmin..=xmax {
            cells.push((x, y));
        }
    }
    cells
}

fn ray_cells(px: i64, py: i64, display_max_x: i64) -> Vec<(i64, i64)> {
    if px >= display_max_x {
        return Vec::new();
    }
    (px + 1..=display_max_x).map(|x| (x, py)).collect()
}

fn ray_cells_to(px: i64, py: i64, x_end: i64) -> Vec<(i64, i64)> {
    if px >= x_end {
        return Vec::new();
    }
    (px + 1..=x_end).map(|x| (x, py)).collect()
}

fn ray_intersections(px: i64, py: i64, edges: &[Edge]) -> Vec<i64> {
    let mut xs = Vec::new();
    for &e in edges {
        if let Edge::V { x, y1, y2 } = e {
            if y1 <= py && py < y2 && x > px {
                xs.push(x);
            }
        }
    }
    xs.sort();
    xs
}

fn set_cell(grid: &mut Vec<Vec<&'static str>>, cfg: &DisplayConfig, x: i64, y: i64, symbol: &'static str) {
    if let Some((ix, iy)) = cfg.to_idx(x, y) {
        grid[iy][ix] = symbol;
    }
}

fn mark_fill(fill_map: &mut Vec<Vec<FillState>>, cfg: &DisplayConfig, x: i64, y: i64, inside: bool) {
    if let Some((ix, iy)) = cfg.to_idx(x, y) {
        fill_map[iy][ix] = if inside { FillState::Inside } else { FillState::Outside };
    }
}

fn apply_holes(overlay: &mut Overlays, hole_map: &HashSet<(i64, i64)>) {
    overlay.holes = hole_map.iter().copied().collect();
}

fn render_frame(
    cfg: &DisplayConfig,
    fill_map: Option<&Vec<Vec<FillState>>>,
    overlays: &Overlays,
    boundary: &HashSet<(i64, i64)>,
    vertices: &HashSet<(i64, i64)>,
    title: &str,
    subtitle: &str,
    delay_ms: u64,
) {
    let mut grid = vec![vec![EMPTY; cfg.width]; cfg.height];

    if let Some(fill) = fill_map {
        for y in cfg.min_y..=cfg.max_y {
            for x in cfg.min_x..=cfg.max_x {
                if let Some((ix, iy)) = cfg.to_idx(x, y) {
                    match fill[iy][ix] {
                        FillState::Inside => grid[iy][ix] = INSIDE,
                        FillState::Outside => grid[iy][ix] = OUTSIDE,
                        FillState::Unknown => {}
                    }
                }
            }
        }
    }

    for &(x, y) in &overlays.rect {
        set_cell(&mut grid, cfg, x, y, RECT);
    }
    for &(x, y) in boundary {
        set_cell(&mut grid, cfg, x, y, BORDER);
    }
    for &(x, y) in vertices {
        set_cell(&mut grid, cfg, x, y, VERTEX);
    }
    for &(x, y) in &overlays.ray {
        set_cell(&mut grid, cfg, x, y, RAY);
    }
    for &(x, y) in &overlays.intersections {
        set_cell(&mut grid, cfg, x, y, INTERSECTION);
    }
    for &(x, y) in &overlays.neighbors {
        set_cell(&mut grid, cfg, x, y, NEIGHBOR);
    }
    if let Some((x, y)) = overlays.current {
        set_cell(&mut grid, cfg, x, y, CURRENT);
    }
    for &(x, y) in &overlays.holes {
        set_cell(&mut grid, cfg, x, y, HOLE);
    }

    let legend = "🟥 vertices 🟨 boundary 🟦 rectangle ⬜ empty\n🔵 current 🟠 neighbors ➡️ ray ❌ hit ⬛ hole ✅ inside ⛔ outside";

    let mut out = String::new();
    out.push_str(CLEAR);
    out.push_str(title);
    out.push('\n');
    out.push_str(subtitle);
    out.push('\n');
    out.push('\n');
    for row in grid {
        for cell in row {
            out.push_str(cell);
        }
        out.push('\n');
    }
    out.push('\n');
    out.push_str(legend);
    out.push('\n');

    print!("{out}");
    io::stdout().flush().unwrap();
    thread::sleep(Duration::from_millis(delay_ms));
}

fn animate_point_check(
    cfg: &DisplayConfig,
    fill_map: &mut Vec<Vec<FillState>>,
    boundary: &HashSet<(i64, i64)>,
    vertices: &HashSet<(i64, i64)>,
    edges: &[Edge],
    base_overlay: &Overlays,
    hole_map: &mut HashSet<(i64, i64)>,
    hole_index: &mut HoleIndex,
    point: (i64, i64),
    title: &str,
    subtitle_prefix: &str,
    delay_ms: u64,
    ray_step_ms: u64,
) -> bool {
    let (px, py) = point;
    let intersections = ray_intersections(px, py, edges);
    let inside = contains_point(px, py, edges);

    for x in (px + 1)..=cfg.display_max_x {
        let mut overlay = base_overlay.clone();
        overlay.current = Some(point);
        overlay.ray = ray_cells_to(px, py, x);
        apply_holes(&mut overlay, hole_map);
        overlay
            .intersections
            .extend(intersections.iter().filter(|&&ix| ix <= x).map(|&ix| (ix, py)));

        let subtitle = format!("{subtitle_prefix} ({}, {}) | луч до x={}", px, py, x);
        render_frame(
            cfg,
            Some(fill_map),
            &overlay,
            boundary,
            vertices,
            title,
            &subtitle,
            ray_step_ms,
        );
    }

    mark_fill(fill_map, cfg, px, py, inside);

    if !inside && !intersections.is_empty() {
        hole_map.insert(point);
        hole_index.insert(point.0, point.1);
    }

    let mut overlay = base_overlay.clone();
    overlay.current = Some(point);
    overlay.ray = ray_cells(px, py, cfg.display_max_x);
    apply_holes(&mut overlay, hole_map);
    overlay
        .intersections
        .extend(intersections.iter().map(|&x| (x, py)));
    let subtitle = format!(
        "{} ({}, {}) | пересечений: {} => {}",
        subtitle_prefix,
        px,
        py,
        intersections.len(),
        if inside { "✅ внутри" } else { "⛔ снаружи" }
    );
    render_frame(
        cfg,
        Some(fill_map),
        &overlay,
        boundary,
        vertices,
        title,
        &subtitle,
        delay_ms,
    );

    inside
}

fn run_animation(points: Vec<(i64, i64)>, speed_ms: u64) {
    if points.len() < 2 {
        println!("Not enough points for animation.");
        return;
    }

    let edges = build_edges(&points);
    let cfg = DisplayConfig::new(&points, 2);
    let pause_ms = speed_ms.saturating_mul(3);
    let ray_step_ms = max(15u64, speed_ms / 3);
    let mut hole_map: HashSet<(i64, i64)> = HashSet::new();
    let mut hole_index = HoleIndex::default();

    let mut all_vertices = HashSet::new();
    for &p in &points {
        all_vertices.insert(p);
    }

    let mut shown_vertices = HashSet::new();
    for (idx, &p) in points.iter().enumerate() {
        shown_vertices.insert(p);
        let title = "Фаза 1/2: построение полигона (вершины)";
        let subtitle = format!(
            "Добавляем вершину {} из {}: ({}, {})",
            idx + 1,
            points.len(),
            p.0,
            p.1
        );
        let mut overlay = Overlays::empty();
        apply_holes(&mut overlay, &hole_map);
        render_frame(
            &cfg,
            None,
            &overlay,
            &HashSet::new(),
            &shown_vertices,
            title,
            &subtitle,
            speed_ms,
        );
    }

    let mut shown_boundary = HashSet::new();
    for i in 0..points.len() {
        let start = points[i];
        let end = points[(i + 1) % points.len()];
        let path = edge_path_between(start, end);
        for (step_idx, &cell) in path.iter().enumerate() {
            shown_boundary.insert(cell);
            let mut overlay = Overlays::empty();
            overlay.current = Some(cell);
            let title = "Фаза 1/2: построение полигона (граница)";
            let subtitle = format!(
                "Ребро {} из {} | шаг {}/{} | ({}, {}) -> ({}, {})",
                i + 1,
                points.len(),
                step_idx + 1,
                path.len(),
                start.0,
                start.1,
                end.0,
                end.1
            );
            apply_holes(&mut overlay, &hole_map);
            render_frame(
                &cfg,
                None,
                &overlay,
                &shown_boundary,
                &all_vertices,
                title,
                &subtitle,
                speed_ms,
            );
        }
    }

    let boundary = build_boundary(&edges);
    let mut overlay = Overlays::empty();
    apply_holes(&mut overlay, &hole_map);
    render_frame(
        &cfg,
        None,
        &overlay,
        &boundary,
        &all_vertices,
        "Фаза 1/2: полигон построен",
        "Далее проверяем прямоугольники через точечные raycast-вызовы",
        pause_ms,
    );

    let mut fill_map = vec![vec![FillState::Unknown; cfg.width]; cfg.height];

    let mut rects: Vec<(u128, i64, i64, i64, i64, (i64, i64), (i64, i64))> =
        Vec::with_capacity(points.len() * (points.len() - 1) / 2);
    for i in 0..points.len() {
        let (x1, y1) = points[i];
        for j in (i + 1)..points.len() {
            let (x2, y2) = points[j];
            let xmin = min(x1, x2);
            let xmax = max(x1, x2);
            let ymin = min(y1, y2);
            let ymax = max(y1, y2);
            let area = (xmax - xmin + 1) as u128 * (ymax - ymin + 1) as u128;
            rects.push((area, xmin, ymin, xmax, ymax, (x1, y1), (x2, y2)));
        }
    }
    rects.sort_by(|a, b| b.0.cmp(&a.0));

    render_frame(
        &cfg,
        Some(&fill_map),
        &overlay,
        &boundary,
        &all_vertices,
        "Фаза 2/2: поиск максимального прямоугольника",
        "Сортировка по площади (убывание), первая валидная = максимум",
        pause_ms,
    );

    for (idx, (area, xmin, ymin, xmax, ymax, p1, p2)) in rects.iter().enumerate() {
        let rect_label = format!(
            "Прямоугольник {} из {} | area={} | ({}, {}) ↔ ({}, {})",
            idx + 1,
            rects.len(),
            area,
            p1.0,
            p1.1,
            p2.0,
            p2.1
        );
        let rect_cells = rect_cells(*xmin, *xmax, *ymin, *ymax);
        let corners = [
            (*xmin, *ymin),
            (*xmin, *ymax),
            (*xmax, *ymin),
            (*xmax, *ymax),
        ];

        if let Some((hx, hy)) = hole_index.intersects(*xmin, *xmax, *ymin, *ymax) {
            let mut overlay = Overlays::empty();
            overlay.rect = rect_cells.clone();
            apply_holes(&mut overlay, &hole_map);
            let subtitle = format!(
                "{rect_label} | ⛔ содержит найденную дыру ({}, {}) => skip",
                hx, hy
            );
            render_frame(
                &cfg,
                Some(&fill_map),
                &overlay,
                &boundary,
                &all_vertices,
                "Фаза 2/2: поиск максимального прямоугольника",
                &subtitle,
                speed_ms,
            );
            continue;
        }

        let mut rect_ok = true;
        for (corner_idx, corner) in corners.iter().enumerate() {
            let mut base_overlay = Overlays::empty();
            base_overlay.rect = rect_cells.clone();
            let prefix = format!("{rect_label} | угол {}/4", corner_idx + 1);
            if !animate_point_check(
                &cfg,
                &mut fill_map,
                &boundary,
                &all_vertices,
                &edges,
                &base_overlay,
                &mut hole_map,
                &mut hole_index,
                *corner,
                "Фаза 2/2: поиск максимального прямоугольника",
                &prefix,
                speed_ms,
                ray_step_ms,
            ) {
                rect_ok = false;
                break;
            }
        }
        if !rect_ok {
            continue;
        }

        for &edge in &edges {
            match edge {
                Edge::V { x, y1, y2 } => {
                    if *xmin < x && x < *xmax {
                        let seg_y1 = max(y1, *ymin);
                        let seg_y2 = min(y2, *ymax);
                        if seg_y1 < seg_y2 {
                            let y_mid = (seg_y1 + seg_y2) / 2;
                            let neighbors = [(x - 1, y_mid), (x + 1, y_mid)];
                            let mut base_overlay = Overlays::empty();
                            base_overlay.rect = rect_cells.clone();
                            base_overlay.neighbors.extend_from_slice(&neighbors);
                            base_overlay.intersections.push((x, y_mid));

                            for (n_idx, neighbor) in neighbors.iter().enumerate() {
                                let prefix = format!(
                                    "{rect_label} | ребро в ({}, {}) | сосед {}/2",
                                    x,
                                    y_mid,
                                    n_idx + 1
                                );
                                if !animate_point_check(
                                    &cfg,
                                    &mut fill_map,
                                    &boundary,
                                    &all_vertices,
                                    &edges,
                                    &base_overlay,
                                    &mut hole_map,
                                    &mut hole_index,
                                    *neighbor,
                                    "Фаза 2/2: поиск максимального прямоугольника",
                                    &prefix,
                                    speed_ms,
                                    ray_step_ms,
                                ) {
                                    rect_ok = false;
                                    break;
                                }
                            }
                            if !rect_ok {
                                break;
                            }
                        }
                    }
                }
                Edge::H { y, x1, x2 } => {
                    if *ymin < y && y < *ymax {
                        let seg_x1 = max(x1, *xmin);
                        let seg_x2 = min(x2, *xmax);
                        if seg_x1 < seg_x2 {
                            let x_mid = (seg_x1 + seg_x2) / 2;
                            let neighbors = [(x_mid, y - 1), (x_mid, y + 1)];
                            let mut base_overlay = Overlays::empty();
                            base_overlay.rect = rect_cells.clone();
                            base_overlay.neighbors.extend_from_slice(&neighbors);
                            base_overlay.intersections.push((x_mid, y));

                            for (n_idx, neighbor) in neighbors.iter().enumerate() {
                                let prefix = format!(
                                    "{rect_label} | ребро в ({}, {}) | сосед {}/2",
                                    x_mid,
                                    y,
                                    n_idx + 1
                                );
                                if !animate_point_check(
                                    &cfg,
                                    &mut fill_map,
                                    &boundary,
                                    &all_vertices,
                                    &edges,
                                    &base_overlay,
                                    &mut hole_map,
                                    &mut hole_index,
                                    *neighbor,
                                    "Фаза 2/2: поиск максимального прямоугольника",
                                    &prefix,
                                    speed_ms,
                                    ray_step_ms,
                                ) {
                                    rect_ok = false;
                                    break;
                                }
                            }
                            if !rect_ok {
                                break;
                            }
                        }
                    }
                }
            }
            if !rect_ok {
                break;
            }
        }

        if rect_ok {
            let mut overlay = Overlays::empty();
            overlay.rect = rect_cells;
            apply_holes(&mut overlay, &hole_map);
            let subtitle = format!("{rect_label} => ✅ валидный (стоп)");
            render_frame(
                &cfg,
                Some(&fill_map),
                &overlay,
                &boundary,
                &all_vertices,
                "Фаза 2/2: поиск максимального прямоугольника",
                &subtitle,
                pause_ms,
            );
            break;
        }
    }
}

fn main() {
    let config = parse_args();
    if config.animate {
        let points = if let Some(path) = config.input_path {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read file '{path}': {e}"));
            parse_points(&text)
        } else {
            parse_points(DEMO_DATASET)
        };
        run_animation(points, config.speed_ms);
        return;
    }

    let path = config.input_path.unwrap_or_else(|| "day09.txt".to_string());
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read file '{path}': {e}"));

    // Parse red points (in order!)
    let pts = parse_points(&text);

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
            let dx = (x1 - x2).unsigned_abs() as u128;
            let dy = (y1 - y2).unsigned_abs() as u128;
            let area = (dx + 1) * (dy + 1);
            if area > best1 {
                best1 = area;
            }
        }
    }

    // Part 2: same, but rectangle must be entirely inside red+green region (polygon fill).
    // Optimization: sort by area descending, first valid = answer; skip rectangles containing known holes.
    let mut rects: Vec<(u128, i64, i64, i64, i64)> = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        let (x1, y1) = pts[i];
        for j in (i + 1)..n {
            let (x2, y2) = pts[j];
            let xmin = min(x1, x2);
            let xmax = max(x1, x2);
            let ymin = min(y1, y2);
            let ymax = max(y1, y2);
            let area = ((xmax - xmin).unsigned_abs() as u128 + 1) * ((ymax - ymin).unsigned_abs() as u128 + 1);
            rects.push((area, xmin, ymin, xmax, ymax));
        }
    }
    rects.sort_by(|a, b| b.0.cmp(&a.0));

    let mut best2: u128 = 0;
    let mut hole_index = HoleIndex::default();
    for (area, xmin, ymin, xmax, ymax) in rects {
        if !hole_index.is_empty() {
            if hole_index.intersects(xmin, xmax, ymin, ymax).is_some() {
                continue;
            }
        }
        match rect_check_with_witness(xmin, xmax, ymin, ymax, &edges) {
            Ok(()) => {
                best2 = area;
                break;
            }
            Err(witness) => {
                if witness.intersections > 0 {
                    hole_index.insert(witness.point.0, witness.point.1);
                }
            }
        }
    }

    println!("Part 1: {best1}");
    println!("Part 2: {best2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dataset() -> Vec<(i64, i64)> {
        vec![
            (1, 1), (8, 1), (8, 3), (3, 3), (3, 4), (8, 4),
            (8, 9), (18, 9), (18, 11), (5, 11), (5, 9), (4, 9),
            (4, 11), (1, 11), (1, 7), (6, 7), (6, 6), (1, 6),
        ]
    }

    #[test]
    fn test_build_edges() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Должно быть столько же рёбер, сколько точек
        assert_eq!(edges.len(), pts.len());

        // Проверяем первое ребро: (1,1) -> (8,1) - горизонтальное
        match edges[0] {
            Edge::H { y, x1, x2 } => {
                assert_eq!(y, 1);
                assert_eq!(x1, 1);
                assert_eq!(x2, 8);
            }
            _ => panic!("First edge should be horizontal"),
        }

        // Второе ребро: (8,1) -> (8,3) - вертикальное
        match edges[1] {
            Edge::V { x, y1, y2 } => {
                assert_eq!(x, 8);
                assert_eq!(y1, 1);
                assert_eq!(y2, 3);
            }
            _ => panic!("Second edge should be vertical"),
        }
    }

    #[test]
    fn test_contains_point_vertices() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Все вершины должны быть "внутри" (на границе)
        for &(x, y) in &pts {
            assert!(
                contains_point(x, y, &edges),
                "Vertex ({}, {}) should be inside polygon",
                x, y
            );
        }
    }

    #[test]
    fn test_contains_point_on_edges() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Точки на рёбрах должны быть внутри
        // На горизонтальном ребре (1,1)-(8,1)
        assert!(contains_point(4, 1, &edges));
        assert!(contains_point(5, 1, &edges));

        // На вертикальном ребре (8,1)-(8,3)
        assert!(contains_point(8, 2, &edges));
    }

    #[test]
    fn test_contains_point_interior() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Точки внутри полигона
        assert!(contains_point(2, 2, &edges));  // Внутри нижней левой части
        assert!(contains_point(5, 5, &edges));  // Внутри средней части
        assert!(contains_point(2, 10, &edges)); // Внутри верхней левой части
    }

    #[test]
    fn test_contains_point_exterior() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Точки снаружи полигона
        assert!(!contains_point(0, 0, &edges));   // Слева снизу
        assert!(!contains_point(20, 10, &edges)); // Справа
        assert!(!contains_point(10, 5, &edges));  // Справа от правой "ноги"
        assert!(!contains_point(10, 8, &edges)); // Справа от полигона на уровне y=8
    }

    #[test]
    fn test_rect_inside_polygon_valid() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Маленький прямоугольник полностью внутри
        assert!(rect_inside_polygon(2, 3, 2, 2, &edges));

        // Прямоугольник с углами в вершинах полигона (нижняя часть)
        assert!(rect_inside_polygon(1, 8, 1, 3, &edges));
    }

    #[test]
    fn test_rect_inside_polygon_invalid() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Прямоугольник выходит за пределы полигона
        assert!(!rect_inside_polygon(0, 10, 0, 10, &edges));

        // Прямоугольник пересекает "вырез" в полигоне
        assert!(!rect_inside_polygon(1, 10, 5, 8, &edges));
    }

    #[test]
    fn test_part1_max_area() {
        let pts = test_dataset();
        let n = pts.len();

        let mut best: u128 = 0;
        for i in 0..n {
            let (x1, y1) = pts[i];
            for j in (i + 1)..n {
                let (x2, y2) = pts[j];
                let dx = (x1 - x2).unsigned_abs() as u128;
                let dy = (y1 - y2).unsigned_abs() as u128;
                let area = (dx + 1) * (dy + 1);
                if area > best {
                    best = area;
                }
            }
        }

        // Максимальная площадь должна быть между (1,1) и (18,11)
        // dx = 17, dy = 10, area = 18 * 11 = 198
        assert_eq!(best, 198);
    }

    #[test]
    fn test_part2_max_area_inside() {
        let pts = test_dataset();
        let edges = build_edges(&pts);
        let n = pts.len();

        let mut best: u128 = 0;
        for i in 0..n {
            let (x1, y1) = pts[i];
            for j in (i + 1)..n {
                let (x2, y2) = pts[j];
                let xmin = min(x1, x2);
                let xmax = max(x1, x2);
                let ymin = min(y1, y2);
                let ymax = max(y1, y2);

                if rect_inside_polygon(xmin, xmax, ymin, ymax, &edges) {
                    let area = ((xmax - xmin).unsigned_abs() as u128 + 1)
                             * ((ymax - ymin).unsigned_abs() as u128 + 1);
                    if area > best {
                        best = area;
                    }
                }
            }
        }

        // Ожидаемый ответ для тестового датасета
        assert_eq!(best, 88);
    }

    #[test]
    fn test_polygon_is_closed() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Последнее ребро должно соединять последнюю и первую точки
        // (1,6) -> (1,1) - вертикальное
        match edges[edges.len() - 1] {
            Edge::V { x, y1, y2 } => {
                assert_eq!(x, 1);
                assert_eq!(y1, 1);
                assert_eq!(y2, 6);
            }
            _ => panic!("Last edge should be vertical from (1,6) to (1,1)"),
        }
    }

    #[test]
    fn test_specific_rectangles() {
        let pts = test_dataset();
        let edges = build_edges(&pts);

        // Прямоугольник в правой "ножке": (8,9) и (18,11)
        // dx = 10, dy = 2, area = 11 * 3 = 33
        assert!(rect_inside_polygon(8, 18, 9, 11, &edges));

        // Прямоугольник между (3,3) и (8,4)
        assert!(rect_inside_polygon(3, 8, 3, 4, &edges));

        // Прямоугольник между (1,1) и (8,3)
        assert!(rect_inside_polygon(1, 8, 1, 3, &edges));
    }
}
