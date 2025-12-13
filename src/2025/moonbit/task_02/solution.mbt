///|
/// Диапазон ID продуктов
pub struct Range {
  start : Int64
  end : Int64
} derive(Show)

///|
/// Ошибка парсинга данных
pub suberror ParseError String

///|
/// Парсит датасет из строки в массив диапазонов
pub fn parse_dataset(raw : String) -> Array[Range] raise ParseError {
  let text = raw.replace(old="\r\n".view(), new="\n".view())
  let result : Array[Range] = []

  for part in text.split(",".view()) {
    let trimmed = part.to_string()
    if trimmed.length() > 0 {
      // Найти позицию дефиса
      let mut dash_pos = -1
      for i = 0; i < trimmed.length(); i = i + 1 {
        if trimmed.code_unit_at(i).to_char() == Some('-') {
          dash_pos = i
          break
        }
      }

      guard dash_pos > 0 else {
        raise ParseError("invalid range format: \{trimmed}")
      }

      let start_str_result = try { trimmed[0:dash_pos] } catch { _ => continue }
      let end_str_result = try { trimmed[dash_pos + 1:trimmed.length()] } catch { _ => continue }

      // Парсим Int64 вручную
      match (parse_int64(start_str_result.to_string()), parse_int64(end_str_result.to_string())) {
        (Some(start), Some(end)) => result.push({ start, end })
        _ => continue
      }
    }
  }

  result
}

///|
/// Парсит Int64 из строки (ручная реализация)
fn parse_int64(s : String) -> Int64? {
  if s.length() == 0 {
    return None
  }

  let mut result = 0L
  for i = 0; i < s.length(); i = i + 1 {
    let c = s.code_unit_at(i).to_char()
    match c {
      Some('0') => result = result * 10L + 0L
      Some('1') => result = result * 10L + 1L
      Some('2') => result = result * 10L + 2L
      Some('3') => result = result * 10L + 3L
      Some('4') => result = result * 10L + 4L
      Some('5') => result = result * 10L + 5L
      Some('6') => result = result * 10L + 6L
      Some('7') => result = result * 10L + 7L
      Some('8') => result = result * 10L + 8L
      Some('9') => result = result * 10L + 9L
      _ => return None
    }
  }

  Some(result)
}

///|
/// Вспомогательная функция для инициализации puzzle_input
fn init_puzzle_input() -> Array[Range] {
  try parse_dataset(dataset_raw) catch {
    _ => []
  } noraise {
    ranges => ranges
  }
}

///|
/// Публичная переменная с распарсенным датасетом
pub let puzzle_input : Array[Range] = init_puzzle_input()

///|
/// Проверяет, является ли число невалидным ID
/// Невалидный ID - это число, строковое представление которого
/// состоит из двух одинаковых половин
pub fn is_invalid_id(n : Int64) -> Bool {
  let s = n.to_string()
  let len = s.length()

  // Длина должна быть четной
  if len % 2 != 0 {
    return false
  }

  let mid = len / 2
  let first_half = try {
    s[0:mid]
  } catch {
    _ => return false
  }
  let second_half = try {
    s[mid:len]
  } catch {
    _ => return false
  }

  first_half == second_half
}

///|
/// Part 1: суммирует все невалидные ID в диапазонах
pub fn solve(ranges : Array[Range]) -> Int64 {
  let mut sum = 0L

  for range in ranges {
    let mut current = range.start
    while current <= range.end {
      if is_invalid_id(current) {
        sum = sum + current
      }
      current = current + 1L
    }
  }

  sum
}

///|
/// Part 2: пока неизвестно
pub fn solve2(_ranges : Array[Range]) -> Int64 {
  0L
}
