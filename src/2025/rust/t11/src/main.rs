use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io;
use std::mem;

use num_bigint::BigUint;
use num_traits::{One, Zero};

// Константы для Part 2 - битовые маски посещенных узлов
const STATES_PER_NODE: usize = 4;
const VISITED_A: u8 = 0b01;
const VISITED_B: u8 = 0b10;
const VISITED_BOTH: u8 = 0b11;

#[derive(Debug)]
struct Graph {
    id: HashMap<String, usize>,
    adj: Vec<Vec<usize>>,
}

#[derive(Debug)]
enum Count {
    Finite(BigUint),
    Infinite,
}

fn parse_graph(input: &str) -> Result<Graph, String> {
    let mut id: HashMap<String, usize> = HashMap::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();

    // Вспомогательная функция для получения или создания ID узла
    let get_or_insert_id = |s: &str,
                           id: &mut HashMap<String, usize>,
                           adj: &mut Vec<Vec<usize>>|
                           -> usize {
        if let Some(&v) = id.get(s) {
            return v;
        }
        let v = id.len();
        id.insert(s.to_string(), v);
        adj.push(Vec::new());
        v
    };

    // чтобы "out" точно существовал
    get_or_insert_id("out", &mut id, &mut adj);

    for (lineno, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let (lhs, rhs) = line
            .split_once(':')
            .ok_or_else(|| format!("Bad line {}: expected 'name: a b c', got: {}", lineno + 1, raw))?;

        let from = lhs.trim();
        let from_id = get_or_insert_id(from, &mut id, &mut adj);

        // Сначала собираем токены, затем получаем их ID
        let tokens: Vec<&str> = rhs.split_whitespace().collect();
        let mut outs: Vec<usize> = Vec::new();
        for tok in tokens {
            outs.push(get_or_insert_id(tok, &mut id, &mut adj));
        }

        // если узел объявлен дважды (обычно нет), победит последнее объявление
        adj[from_id] = outs;
    }

    Ok(Graph { id, adj })
}

// Построение обратного графа для любого списка смежности
fn build_reverse_graph(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = adj.len();
    let mut rev: Vec<Vec<usize>> = vec![Vec::new(); n];
    for v in 0..n {
        for &to in &adj[v] {
            rev[to].push(v);
        }
    }
    rev
}

fn compute_can_reach_end_base(adj: &[Vec<usize>], end: usize) -> Vec<bool> {
    let n = adj.len();
    let rev = build_reverse_graph(adj);

    let mut can = vec![false; n];
    let mut q = VecDeque::new();
    can[end] = true;
    q.push_back(end);

    while let Some(x) = q.pop_front() {
        for &p in &rev[x] {
            if !can[p] {
                can[p] = true;
                q.push_back(p);
            }
        }
    }
    can
}

fn count_paths_part1(g: &Graph, start_name: &str, end_name: &str) -> Count {
    let start = match g.id.get(start_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };
    let end = match g.id.get(end_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };

    // отсекаем всё, что не может дойти до end
    let can_reach_end = compute_can_reach_end_base(&g.adj, end);
    if !can_reach_end[start] {
        return Count::Finite(BigUint::zero());
    }

    // итеративный DFS по достижимому подграфу + детект циклов
    // color: 0=unvisited, 1=visiting, 2=done
    let n = g.adj.len();
    let mut color = vec![0u8; n];
    let mut order: Vec<usize> = Vec::with_capacity(n);

    let mut stack: Vec<(usize, usize)> = Vec::with_capacity(n);
    color[start] = 1;
    stack.push((start, 0));

    while let Some((v, i)) = stack.pop() {
        if i < g.adj[v].len() {
            stack.push((v, i + 1));
            let to = g.adj[v][i];
            if !can_reach_end[to] {
                continue;
            }
            match color[to] {
                0 => {
                    color[to] = 1;
                    stack.push((to, 0));
                }
                1 => {
                    // цикл на пути к end => бесконечно много путей
                    return Count::Infinite;
                }
                _ => {}
            }
        } else {
            color[v] = 2;
            // Не добавляем end в order, так как ways[end] уже инициализирован
            if v != end {
                order.push(v);
            }
        }
    }

    // DP по пост-ордеру: ways[end]=1, ways[v]=sum(ways[to])
    let mut ways = vec![BigUint::zero(); g.adj.len()];
    ways[end] = BigUint::one();

    for &v in &order {
        let mut sum = BigUint::zero();
        for &to in &g.adj[v] {
            if can_reach_end[to] {
                sum += &ways[to];
            }
        }
        ways[v] = sum;
    }

    Count::Finite(mem::take(&mut ways[start]))
}

fn count_paths_part2(g: &Graph, start_name: &str, end_name: &str, a_name: &str, b_name: &str) -> Count {
    let start = match g.id.get(start_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };
    let end = match g.id.get(end_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };
    let a = match g.id.get(a_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };
    let b = match g.id.get(b_name) {
        Some(&v) => v,
        None => return Count::Finite(BigUint::zero()),
    };

    let n = g.adj.len();
    let states = n * STATES_PER_NODE;

    // Предвычисляем биты для всех узлов
    let mut node_bits = vec![0u8; n];
    node_bits[a] = VISITED_A;
    node_bits[b] = VISITED_B;

    let sid = |v: usize, mask: u8| -> usize { v * STATES_PER_NODE + (mask as usize) };

    let start_mask = node_bits[start];
    let start_state = sid(start, start_mask);
    let accept_state = sid(end, VISITED_BOTH);

    // Строим обратные рёбра для графа состояний (4*N),
    // чтобы отметить какие состояния вообще могут дойти до accept_state.
    let mut rev: Vec<Vec<usize>> = vec![Vec::new(); states];
    for v in 0..n {
        for mask in 0u8..=3u8 {
            let from_state = sid(v, mask);
            for &to in &g.adj[v] {
                let next_mask = mask | node_bits[to];
                let to_state = sid(to, next_mask);
                rev[to_state].push(from_state);
            }
        }
    }

    // can_reach_accept[state] = существует путь state -> accept_state
    let mut can_reach_accept = vec![false; states];
    let mut q = VecDeque::new();
    can_reach_accept[accept_state] = true;
    q.push_back(accept_state);

    while let Some(x) = q.pop_front() {
        for &p in &rev[x] {
            if !can_reach_accept[p] {
                can_reach_accept[p] = true;
                q.push_back(p);
            }
        }
    }

    if !can_reach_accept[start_state] {
        return Count::Finite(BigUint::zero());
    }

    // DFS по графу состояний, но только по тем состояниям, которые могут дойти до accept.
    let mut color = vec![0u8; states]; // 0/1/2
    let mut order: Vec<usize> = Vec::with_capacity(states);
    let mut stack: Vec<(usize, usize)> = Vec::with_capacity(states); // (state, next_edge_idx)

    color[start_state] = 1;
    stack.push((start_state, 0));

    while let Some((st, i)) = stack.pop() {
        let v = st / 4;
        let mask = (st % 4) as u8;

        if i < g.adj[v].len() {
            stack.push((st, i + 1));
            let to = g.adj[v][i];
            let next_mask = mask | node_bits[to];
            let nxt = sid(to, next_mask);

            if !can_reach_accept[nxt] {
                continue;
            }

            match color[nxt] {
                0 => {
                    color[nxt] = 1;
                    stack.push((nxt, 0));
                }
                1 => {
                    // цикл в зоне, из которой достижим accept => бесконечно много путей
                    return Count::Infinite;
                }
                _ => {}
            }
        } else {
            color[st] = 2;
            // Не добавляем accept_state в order, так как ways[accept_state] уже инициализирован
            if st != accept_state {
                order.push(st);
            }
        }
    }

    // DP: ways[accept]=1, ways[st]=sum(ways[next])
    let mut ways: Vec<BigUint> = vec![BigUint::zero(); states];
    ways[accept_state] = BigUint::one();

    for &st in &order {
        let v = st / 4;
        let mask = (st % 4) as u8;

        let mut sum = BigUint::zero();
        for &to in &g.adj[v] {
            let next_mask = mask | node_bits[to];
            let nxt = sid(to, next_mask);
            if can_reach_accept[nxt] {
                sum += &ways[nxt];
            }
        }
        ways[st] = sum;
    }

    Count::Finite(mem::take(&mut ways[start_state]))
}

fn print_count(label: &str, c: Count) {
    match c {
        Count::Infinite => println!("{label}: INFINITE"),
        Count::Finite(v) => println!("{label}: {v}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("day11.txt").expect("read day11.txt");
    let g = parse_graph(&input).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // Part 1: you -> out
    let p1 = count_paths_part1(&g, "you", "out");

    // Part 2: svr -> out, must visit dac and fft
    let p2 = count_paths_part2(&g, "svr", "out", "dac", "fft");

    print_count("Part 1", p1);
    print_count("Part 2", p2);

    Ok(())
}
