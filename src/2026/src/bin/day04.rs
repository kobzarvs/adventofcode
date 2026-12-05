use aoclang::aoc;

aoc! { day04 {
common:
    lines = input(2026).lines()

    fn solve_one(s):
        return [(i, c) for i, c in s if c != "?"]
            |> all_pairs
            |> filter((p, q) => p[1] != q[1])     // пары с разными цветами
            |>> (p, q) => q[0] - p[0]             // расстояния между ними
            |> unique
            |> flat_map(divisors)                 // запрещенные делители
            |> 1..=len(s) -- it                   // удаляем делители

part1:
    lines
        |>> solve_one
        |>> min         // минимальный период
        |> sum
        |> print

part2:
    lines
        |> join
        |> solve_one
        |> min
        |> print
}}
