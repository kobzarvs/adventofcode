use aoclang::aoc;

aoc! { day06 {
const:
    P1 = (47, 30)
    P2 = (29, 59)
    P3 = (56, 35)
    TARGET = 2026

common:
    g = input(2026).lines()
        |?>> parse("{int}-{rest}")                               // [(7, "8"), (6, "9,8"), (1, "4,6"), ...]
        |>> ((sub_root, rest) => rest.nums() |>> (sub_root, it)) // [[(7, 8)], [(6, 9), (6, 8)], ...]
        |> flatten                                               // [(7, 8), (6, 9), (6, 8), ...]
        |> graph                                                 // {1: [4, 6, 3], 2: [5, 9], ...}

    // идем по краю сетки от угла до угла
    c0 = g.keys().find(v => len(g[v]) == 2)!
    row = [c0, g[c0][0]]
    while len(g[row[-1]]) == 3:
        prev, cur = row[-2], row[-1]
        node = g[cur].find(v => v != prev and len(g[v]) < 4)!
        row.append(node)

    // разматываем сетку как коврик
    seen = row.to_set()
    rows = [row]
    while len(seen) < len(g):
        row = [v for u in row for v in g[u] if v not in seen]
        seen.extend(row)
        rows.append(row)

    fn coord(id):
        for y, r in rows.enumerate():
            x = r.index(id)
            if x >= 0:
                return (x, y)
        return (0, 0)

part1:
    rows[len(rows) / 2][len(rows[0]) / 2] |> print // центр матрицы

part2:
    // чистая геометрия с решением уравнения по треугольнику (1, 2, 3) через СЛАУ
    l1, l2, l3, lt = coord(1), coord(2), coord(3), coord(TARGET)
    u, v, q = l2 - l1, l3 - l1, lt - l1
    a, b = solve([[u[X], v[X]], [u[Y], v[Y]]], [q[X], q[Y]])!
    U, V = P2 - P1, P3 - P1
    result = [round(P1[X] + a * U[X] + b * V[X]), round(P1[Y] + a * U[Y] + b * V[Y])].join(",")
    print(result)
}}
