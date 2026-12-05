use aoclang::aoc;

aoc! { day05 {
common:
    buttons = input(2026).strip().split(" ")
    // all_combo = flatten([choices(buttons, i) for i in 0..=3])
    all_combo = 1..4 |>> choices(buttons, it) |> flatten

    fn press(display, button):
        return match button {
            parse("[{int}]", val) => val if display == 0 else int(str(display) + str(val)),
            parse("[*{int}]", val) => display * val,
            parse("[/{int}]", val) => display / val,
            parse("[{int}->{int}]", (a, b)) => int(str(display).replace(str(a), str(b))),
            parse("[oct]") => from_digits(digits(display, 8)),
            parse("[bksp]") => display / 10,
        }

    fn press4(display, button):
        nxt = press(display, button)
        return nxt if len(str(nxt)) <= 4 else display

part1:
    all_combo |>> fold(0, press) |> to_set |> sum |> print

part2:
    dfs(0, d => [press4(d, b) for b in buttons]) |> sum |> print
}}
