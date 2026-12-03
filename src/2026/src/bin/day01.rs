use aoclang::aoc;

aoc! { day01 {
    common:
        // nums = input(2026, "day01.test.txt").nums()
        nums = input(2026).nums()

    part1:
        top3 = [x[0] for x in most_common(nums, 3)]
        result = prod(top3)
        print(result)

    part2:
        bottom3 = [x[0] for x in least_common(nums, 3)]
        result = prod(bottom3)
        print(result)
}}
