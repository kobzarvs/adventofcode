use aoclang::aoc;

aoc! { day02 {
    const:
        COLORS = "roygbv".chars()
        ORDER = "rvbgyo".chars()

    common:
        program = input(2026).strip().chars()

        fn dist(prog):
            ring = COLORS
            total = 0
            for c in prog:
                total += ring.rotate_to!(c)
            return total

    part1:
        print("part1:", dist(program))

    part2:
        sorted!(program, key=c => ORDER.index(c))
        print("part2:", dist(program))
}}
