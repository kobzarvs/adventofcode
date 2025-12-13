// Скрипт для проверки результата

test "puzzle_result" {
  let (cells, regions) = puzzle_input

  // Вычисляем результат
  let result = solve(cells, regions)

  // Выводим информацию
  println("Cells:")
  for i = 0; i < cells.length(); i = i + 1 {
    println("  [\{i}]: \{cells[i]}")
  }
  println("\nTotal regions: \{regions.length()}")
  println("Fitting regions: \{result}")

  // Проверяем базовые условия
  inspect(cells.length(), content="6")
  inspect(regions.length() > 0, content="true")
}
