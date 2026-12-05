use aoclang::aoc;

aoc! { day03 {
common:
    grid = input(2026) |> Grid
    pts = grid.find_all("#")
    is_forest = (x) => x == '#'

part1:
    squares = 0

    for p1, p2 in all_pairs(pts):
        continue if p1 == p2
        delta = p2 - p1
        if delta[0] == delta[1]:
            rect = Rectangle(p1, p2)
            // squares += 1 if  all([grid[xy] == '#' for xy in rect.corners()])
            squares += 1 if rect.corners() |>> grid[it] |> all(is_forest)

    print(squares)

part2:
    seen = set(pts)
    count_squares = all_pairs(pts)
        |> filter((a, b) => b[X] > a[X])
        |>> (a, b) => (a, b, perp(b - a))
        |> count_if((a, b, p) => a + p in seen and b + p in seen)

    // pts |> count_squares |> print
    print(count_squares)
}}
