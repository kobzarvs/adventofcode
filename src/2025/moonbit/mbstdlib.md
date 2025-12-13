# MoonBit Standard Library Reference

## Модули стандартной библиотеки

| Модуль | Описание |
|--------|----------|
| `array` | Динамические массивы |
| `bigint` | Большие целые числа |
| `bool` | Логический тип |
| `buffer` | Буферы для построения строк |
| `byte` / `bytes` | Работа с байтами |
| `char` | Символы Unicode |
| `deque` | Двусторонняя очередь |
| `double` / `float` | Числа с плавающей точкой |
| `hashmap` | Хэш-таблица |
| `hashset` | Множество на основе хэш-таблицы |
| `immut` | Неизменяемые структуры данных |
| `int` / `int16` / `int64` | Целые числа |
| `json` | Работа с JSON |
| `list` | Связные списки |
| `math` | Математические функции |
| `option` | Опциональные значения |
| `priority_queue` | Приоритетная очередь |
| `queue` | Очередь FIFO |
| `random` | Генерация случайных чисел |
| `result` | Результат с ошибкой |
| `set` | Множество |
| `sorted_map` / `sorted_set` | Отсортированные коллекции |
| `strconv` | Конвертация строк |
| `string` | Строки |
| `test` | Тестирование |
| `uint` / `uint16` / `uint64` | Беззнаковые целые |

---

## Базовые типы данных

### Числовые типы
```moonbit
let i : Int = 42
let i64 : Int64 = 42L
let u : UInt = 42U
let d : Double = 3.14
let big : BigInt = 12345678901234567890N
```

### Строки
```moonbit
let s = "Hello"
let interpolated = "Value: \{x}"     // интерполяция
let char_code = s.code_unit_at(0)    // получить код символа
let len = s.length()                 // длина строки
```

### Массивы
```moonbit
let arr = [1, 2, 3]
let first = arr[0]
arr[0] = 10                  // мутабельное изменение
let len = arr.length()

// Итерация
for item in arr { ... }
for i, item in arr { ... }   // с индексом

// Методы
arr.push(4)                  // добавить в конец
arr.pop()                    // удалить с конца
arr.map(fn(x) { x * 2 })
arr.filter(fn(x) { x > 0 })
arr.fold(init=0, fn(acc, x) { acc + x })
arr.iter()                   // получить итератор
```

### Option и Result
```moonbit
// Option
let opt : Int? = Some(42)
let none : Int? = None

match opt {
  Some(v) => println(v)
  None => println("empty")
}

// Result
let res : Result[Int, String] = Ok(42)
let err : Result[Int, String] = Err("error")

match res {
  Ok(v) => println(v)
  Err(e) => println(e)
}
```

---

## Функции и методы

### Определение функций
```moonbit
// Обычная функция
fn add(a : Int, b : Int) -> Int {
  a + b
}

// С именованными аргументами
fn greet(name~ : String, greeting~ : String = "Hello") -> String {
  "\{greeting}, \{name}!"
}
greet(name="World")  // "Hello, World!"

// Функция с ошибкой
fn divide(a : Int, b : Int) -> Int raise {
  if b == 0 { raise Failure("division by zero") }
  a / b
}
```

### Методы типов
```moonbit
fn Int::double(self : Int) -> Int {
  self * 2
}

let x = 5
x.double()  // 10
```

---

## Управляющие конструкции

### Условия
```moonbit
let result = if x > 0 { "positive" } else { "non-positive" }
```

### Циклы
```moonbit
// while
while condition { ... }

// for с диапазоном
for i = 0; i < n; i = i + 1 { ... }

// for-in
for item in collection { ... }
for i, item in collection { ... }  // с индексом

// loop с continue
loop (i, sum) = (0, 0) {
  if i >= n { break sum }
  continue (i + 1, sum + arr[i])
}
```

### Pattern Matching
```moonbit
match value {
  0 => "zero"
  n if n > 0 => "positive"
  _ => "negative"
}

// Деструктуризация
match tuple {
  (a, b) => a + b
}

match arr {
  [] => "empty"
  [x] => "one element"
  [x, y, ..rest] => "two or more"
}
```

---

## Обработка ошибок

### Определение ошибок
```moonbit
suberror DivError String
suberror ParseError { InvalidChar(Char), UnexpectedEnd }
```

### Выброс и обработка
```moonbit
// Выброс ошибки
fn parse(s : String) -> Int raise ParseError {
  if s.length() == 0 { raise ParseError::UnexpectedEnd }
  // ...
}

// Try-catch
try {
  parse("")
} catch {
  ParseError::UnexpectedEnd => 0
  _ => -1
}

// Преобразование в Result
let result = try? parse(input)  // Result[Int, Error]

// Паника при ошибке
let value = try! parse(input)   // паника если ошибка
```

---

## Коллекции

### HashMap
```moonbit
let map : HashMap[String, Int] = HashMap::new()
map.set("key", 42)
let value = map.get("key")      // Int?
map.contains("key")             // Bool
map.remove("key")
for k, v in map { ... }
```

### HashSet
```moonbit
let set : HashSet[Int] = HashSet::new()
set.insert(1)
set.contains(1)                 // Bool
set.remove(1)
```

### List (неизменяемый)
```moonbit
let list = @list.of([1, 2, 3])
let head = list.head()          // Int?
let tail = list.tail()          // List[Int]?
let mapped = list.map(fn(x) { x * 2 })
let filtered = list.filter(fn(x) { x > 0 })
let sum = list.fold(init=0, fn(acc, x) { acc + x })
```

### Queue / Deque
```moonbit
let q : Queue[Int] = Queue::new()
q.push(1)
let front = q.pop()             // Int?

let dq : Deque[Int] = Deque::new()
dq.push_front(1)
dq.push_back(2)
```

---

## JSON

### Тип Json
```moonbit
enum Json {
  Null
  True
  False
  Number(Double)
  String(String)
  Array(Array[Json])
  Object(Map[String, Json])
}
```

### Работа с JSON
```moonbit
// Создание
let json : Json = { "name": "Alice", "age": 30 }

// Доступ
let name = json.value("name").as_string()  // String?
let age = json.value("age").as_number()    // Double?

// Сериализация
let str = json.stringify()
let pretty = json.stringify(indent=2)
```

---

## Трейты

### Встроенные трейты
```moonbit
trait Eq { op_equal(Self, Self) -> Bool }
trait Compare { compare(Self, Self) -> Int }
trait Hash { hash(Self) -> Int }
trait Show { to_string(Self) -> String }
trait Default { default() -> Self }
```

### Автоматический вывод
```moonbit
struct Point {
  x : Int
  y : Int
} derive(Eq, Compare, Show, Default)
```

### Реализация трейта
```moonbit
impl Show for MyType with to_string(self) {
  "MyType(...)"
}
```

---

## Тестирование

```moonbit
test "example" {
  let result = add(2, 3)
  inspect(result, content="5")
}

test "with assertion" {
  assert_eq(add(2, 3), 5)
  assert_true(is_valid(input))
}
```

---

## Полезные паттерны

### Парсинг чисел из строки
```moonbit
fn parse_int(s : String) -> Int {
  let mut result = 0
  let mut i = 0
  while i < s.length() {
    let c = s.code_unit_at(i).to_int()
    if c >= 48 && c <= 57 {  // '0'-'9'
      result = result * 10 + (c - 48)
    }
    i = i + 1
  }
  result
}
```

### Итерация с аккумулятором
```moonbit
fn sum(arr : Array[Int]) -> Int {
  let mut acc = 0
  for x in arr {
    acc = acc + x
  }
  acc
}

// Или через fold
arr.fold(init=0, fn(acc, x) { acc + x })
```

### Работа с Option
```moonbit
let value = opt.or(default_value)           // unwrap с default
let mapped = opt.map(fn(x) { x * 2 })       // трансформация
let flat = opt.bind(fn(x) { get_next(x) })  // flatMap
```

---

## Ссылки

- [Документация MoonBit](https://docs.moonbitlang.com/)
- [GitHub Core Library](https://github.com/moonbitlang/core)
- [Mooncakes Registry](https://mooncakes.io/)
