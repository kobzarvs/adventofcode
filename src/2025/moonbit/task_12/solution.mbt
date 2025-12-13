///|
/// Регион с размерами и количеством ячеек каждого типа
pub struct Region {
  width : Int
  height : Int
  counts : Array[Int]  // [n0, n1, n2, n3, n4, n5]
} derive(Show)

///|
/// Подсчитывает количество символов '#' в строке
pub fn count_hashes(s : String) -> Int {
  let mut count = 0
  for i = 0; i < s.length(); i = i + 1 {
    if s.code_unit_at(i).to_char() == Some('#') {
      count = count + 1
    }
  }
  count
}

///|
/// Помощник для парсинга Int
fn parse_int_safe(s : String) -> Int? {
  try { Some(@strconv.parse_int(s)) } catch { _ => None }
}

///|
/// Парсит датасет и возвращает (cells, regions)
/// cells - массив из 6 элементов с количеством '#' для каждого блока
/// regions - массив регионов
pub fn parse_dataset(raw : String) -> (Array[Int], Array[Region]) {
  let text = raw.replace(old="\r\n".view(), new="\n".view())
  let lines : Array[String] = []
  for line in text.split("\n".view()) {
    lines.push(line.to_string())
  }

  let cells : Array[Int] = [0, 0, 0, 0, 0, 0]
  let regions : Array[Region] = []

  let mut i = 0

  // Фаза 1: Парсинг ячеек (0-5)
  while i < lines.length() {
    let line = lines[i]
    if line.length() == 0 {
      i = i + 1
      continue
    }

    // Проверяем, не началась ли секция регионов
    if line.contains("x") && line.contains(":") {
      break
    }

    // Проверяем формат "<idx>:"
    if line.has_suffix(":") {
      match parse_int_safe(try { line[0:line.length() - 1].to_string() } catch { _ => "" }) {
        Some(idx) => {
          if idx >= 0 && idx < 6 && i + 3 < lines.length() {
            let line1 = lines[i + 1]
            let line2 = lines[i + 2]
            let line3 = lines[i + 3]

            let total = count_hashes(line1) + count_hashes(line2) + count_hashes(line3)
            cells[idx] = total

            i = i + 4
            continue
          }
        }
        None => ()
      }
    }

    i = i + 1
  }

  // Фаза 2: Парсинг регионов
  while i < lines.length() {
    let line = lines[i]
    if line.length() == 0 {
      i = i + 1
      continue
    }

    // Формат: "WxH: n0 n1 n2 n3 n4 n5"
    if line.contains("x") && line.contains(":") {
      // Найти позицию ':'
      let mut colon_pos = -1
      for j = 0; j < line.length(); j = j + 1 {
        if line.code_unit_at(j).to_char() == Some(':') {
          colon_pos = j
          break
        }
      }

      if colon_pos > 0 {
        let wh = try { line[0:colon_pos].to_string() } catch { _ => "" }
        let rest = try { line[colon_pos + 1:line.length()].to_string() } catch { _ => "" }

        // Найти позицию 'x'
        let mut x_pos = -1
        for j = 0; j < wh.length(); j = j + 1 {
          if wh.code_unit_at(j).to_char() == Some('x') {
            x_pos = j
            break
          }
        }

        if x_pos > 0 {
          let w_str = try { wh[0:x_pos].to_string() } catch { _ => "" }
          let h_str = try { wh[x_pos + 1:wh.length()].to_string() } catch { _ => "" }

          match (parse_int_safe(w_str), parse_int_safe(h_str)) {
            (Some(width), Some(height)) => {
              let counts : Array[Int] = []
              // Парсить числа из rest, разделенные пробелами
              let parts : Array[String] = []
              for part in rest.split(" ".view()) {
                let s = part.to_string()
                if s.length() > 0 {
                  parts.push(s)
                }
              }

              for part in parts {
                match parse_int_safe(part) {
                  Some(n) => counts.push(n)
                  None => ()
                }
              }

              if counts.length() == 6 {
                regions.push({ width, height, counts })
              }
            }
            _ => ()
          }
        }
      }
    }

    i = i + 1
  }

  (cells, regions)
}

///|
/// Проверяет, подходит ли регион
pub fn check_region(cells : Array[Int], region : Region) -> Bool {
  let mut need = 0
  for i = 0; i < 6; i = i + 1 {
    need = need + region.counts[i] * cells[i]
  }
  need <= region.width * region.height
}

///|
/// Решение задачи: считает количество подходящих регионов
pub fn solve(cells : Array[Int], regions : Array[Region]) -> Int {
  let mut count = 0
  for region in regions {
    if check_region(cells, region) {
      count = count + 1
    }
  }
  count
}

///|
/// Публичная переменная с распарсенным датасетом
pub let puzzle_input : (Array[Int], Array[Region]) = parse_dataset(dataset_raw)
