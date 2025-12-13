test "is_invalid_id_simple" {
  inspect(is_invalid_id(11L), content="true")
  inspect(is_invalid_id(22L), content="true")
  inspect(is_invalid_id(99L), content="true")
  inspect(is_invalid_id(101L), content="false")
  inspect(is_invalid_id(10L), content="false")
}

test "is_invalid_id_complex" {
  inspect(is_invalid_id(1010L), content="true")
  inspect(is_invalid_id(123123L), content="true")
  inspect(is_invalid_id(1188511885L), content="true")
  inspect(is_invalid_id(222222L), content="true")
  inspect(is_invalid_id(446446L), content="true")
  inspect(is_invalid_id(38593859L), content="true")
}

test "is_invalid_id_edge_cases" {
  inspect(is_invalid_id(1L), content="false")
  inspect(is_invalid_id(100L), content="false")
  inspect(is_invalid_id(1000L), content="false")
}

test "example_from_readme" {
  let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124"
  let ranges = try! parse_dataset(input)
  let result = solve(ranges)
  inspect(result, content="1227775554")
}

test "parse_single_range" {
  let ranges = try! parse_dataset("11-22")
  inspect(ranges.length(), content="1")
  inspect(ranges[0].start, content="11")
  inspect(ranges[0].end, content="22")
}

test "parse_multiple_ranges" {
  let ranges = try! parse_dataset("11-22,95-115")
  inspect(ranges.length(), content="2")
  inspect(ranges[0].start, content="11")
  inspect(ranges[0].end, content="22")
  inspect(ranges[1].start, content="95")
  inspect(ranges[1].end, content="115")
}

test "parse_real_dataset" {
  inspect(puzzle_input.length() > 0, content="true")
}
