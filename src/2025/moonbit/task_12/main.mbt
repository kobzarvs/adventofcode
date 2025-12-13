///|
/// Standalone runner for task_12
fn main {
  println("=== Day 12: Space Exploration ===\n")

  let (cells, regions) = puzzle_input

  println("Cells:")
  for i = 0; i < cells.length(); i = i + 1 {
    println("  [\{i}]: \{cells[i]}")
  }

  let result = solve(cells, regions)

  println("\nTotal regions: \{regions.length()}")
  println("Fitting regions: \{result}")
  println("\nAnswer: \{result}")
}
