// Константы
let dial_size : Int = 100
let start_position : Int = 50

///|
/// Ошибка парсинга инструкции
priv suberror ParseError String

///|
/// Парсит датасет из строки в массив инструкций
fn parse_dataset(raw : String) -> Array[String] {
  let text = raw.replace(old="\r\n".view(), new="\n".view())
  let result : Array[String] = []
  for line in text.split("\n".view()) {
    if line.length() > 0 {
      result.push(line.to_string())
    }
  }
  result
}

///|
/// Публичная переменная с распарсенным датасетом
pub let puzzle_input : Array[String] = parse_dataset(dataset_raw)

///|
/// Направление вращения циферблата
priv enum Direction {
  Left   // к меньшим числам
  Right  // к большим числам
}

///|
/// Инструкция вращения
priv struct Instruction {
  direction : Direction
  distance : Int
}

///|
/// Парсит инструкцию вида "L123" или "R456"
fn parse_instruction(s : String) -> Instruction raise ParseError {
  let v = s.view()
  guard v.length() > 0 else { raise ParseError("empty instruction") }

  let direction = match v.code_unit_at(0).to_char() {
    Some('L') => Left
    Some('R') => Right
    _ => raise ParseError("invalid direction: \{s}")
  }

  let distance = try {
    @strconv.parse_int(s[1:])
  } catch {
    _ => raise ParseError("invalid distance: \{s}")
  }

  { direction, distance }
}

///|
/// Нормализует позицию к диапазону [0, dial_size)
fn normalize(position : Int) -> Int {
  ((position % dial_size) + dial_size) % dial_size
}

///|
/// Вычисляет новую позицию после вращения
fn rotate(position : Int, instruction : Instruction) -> Int {
  let delta = match instruction.direction {
    Left => -instruction.distance
    Right => instruction.distance
  }
  normalize(position + delta)
}

///|
/// Считает сколько раз стрелка проходит через 0 при вращении
fn count_zero_crossings(pos : Int, instruction : Instruction) -> Int {
  let dist = instruction.distance
  match instruction.direction {
    Left => {
      if pos > 0 && dist >= pos {
        (dist - pos) / dial_size + 1
      } else if pos == 0 {
        dist / dial_size
      } else {
        0
      }
    }
    Right => {
      if pos == 0 {
        dist / dial_size
      } else {
        let remaining = dial_size - pos
        if dist >= remaining {
          (dist - remaining) / dial_size + 1
        } else {
          0
        }
      }
    }
  }
}

///|
/// Part 1: считает сколько раз позиция равна 0 после поворотов
pub fn solve(instructions : Array[String]) -> Int {
  let (_, count) = instructions.iter()
    .fold(init=(start_position, 0), fn(state, s) {
      let (pos, cnt) = state
      let new_pos = rotate(pos, try! parse_instruction(s))
      (new_pos, if new_pos == 0 { cnt + 1 } else { cnt })
    })
  count
}

///|
/// Part 2: считает ВСЕ моменты когда стрелка на 0 (включая промежуточные)
pub fn solve2(instructions : Array[String]) -> Int {
  let (_, count) = instructions.iter()
    .fold(init=(start_position, 0), fn(state, s) {
      let (pos, cnt) = state
      let instr = try! parse_instruction(s)
      (rotate(pos, instr), cnt + count_zero_crossings(pos, instr))
    })
  count
}
