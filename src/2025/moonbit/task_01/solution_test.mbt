test "example_part1" {
  let instructions = ["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82"]
  let result = solve(instructions)
  inspect(result, content="3")
}

test "example_part2" {
  let instructions = ["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82"]
  let result = solve2(instructions)
  inspect(result, content="6")
}

test "rotate_right" {
  // R19 от 50 = 69
  inspect(solve(["R19"]), content="0")  // не 0
  // R50 от 50 = 0
  inspect(solve(["R50"]), content="1")  // ровно 0
}

test "rotate_left" {
  // L50 от 50 = 0
  inspect(solve(["L50"]), content="1")
  // L51 от 50 = 99
  inspect(solve(["L51"]), content="0")
}

test "wrap_around" {
  // L60 от 50 = 90 (через 0)
  inspect(solve(["L60"]), content="0")
  // R60 от 50 = 10 (через 0)
  inspect(solve(["R60"]), content="0")
}

test "r1000_from_50" {
  // R1000 от 50: проходит через 0 десять раз
  let result = solve2(["R1000"])
  inspect(result, content="10")
}

test "multiple_crossings" {
  // L200 от 50: проходит через 0 дважды (на 50 и на 150 шагах)
  let result = solve2(["L200"])
  inspect(result, content="2")
}
