test "count_hashes" {
  inspect(count_hashes(".##"), content="2")
  inspect(count_hashes("##."), content="2")
  inspect(count_hashes("#.."), content="1")
  inspect(count_hashes("..."), content="0")
  inspect(count_hashes("###"), content="3")
}

test "parse_cells" {
  let input = "0:\n.##\n##.\n#..\n"
  let (cells, _) = parse_dataset(input)
  inspect(cells[0], content="5")  // 2 + 2 + 1 = 5
}

test "parse_region" {
  let input = "36x46: 46 47 43 46 36 38\n"
  let (_, regions) = parse_dataset(input)
  inspect(regions.length(), content="1")
  inspect(regions[0].width, content="36")
  inspect(regions[0].height, content="46")
  inspect(regions[0].counts[0], content="46")
  inspect(regions[0].counts[5], content="38")
}

test "check_region_from_parse" {
  let cells = [5, 7, 6, 7, 7, 8]
  let input = "36x46: 46 47 43 46 36 38\n"
  let (_, regions) = parse_dataset(input)
  // need = 46*5 + 47*7 + 43*6 + 46*7 + 36*7 + 38*8
  //      = 230 + 329 + 258 + 322 + 252 + 304 = 1695
  // area = 36 * 46 = 1656
  // 1695 <= 1656? false
  inspect(check_region(cells, regions[0]), content="false")
}

test "check_region_fits_small" {
  let cells = [1, 1, 1, 1, 1, 1]
  let input = "10x10: 2 2 2 2 2 2\n"
  let (_, regions) = parse_dataset(input)
  // need = 2 + 2 + 2 + 2 + 2 + 2 = 12
  // area = 100
  // 12 <= 100? true
  inspect(check_region(cells, regions[0]), content="true")
}

test "parse_full_dataset" {
  let (cells, regions) = puzzle_input
  inspect(cells.length(), content="6")
  inspect(regions.length() > 0, content="true")
}
