# MoonBit Language Reference

## Типы данных

### Встроенные типы
| Тип | Описание | Литерал |
|-----|----------|---------|
| `Unit` | Отсутствие значения | `()` |
| `Bool` | Логический | `true`, `false` |
| `Int` | 32-bit signed | `42`, `0b101`, `0o77`, `0xFF` |
| `Int64` | 64-bit signed | `42L` |
| `UInt` | 32-bit unsigned | `42U` |
| `UInt64` | 64-bit unsigned | `42UL` |
| `Double` | 64-bit float | `3.14`, `1e10` |
| `Float` | 32-bit float | `3.14` |
| `Char` | Unicode code point | `'A'`, `'\n'`, `'\u{1F600}'` |
| `String` | UTF-16 строка | `"hello"`, `"\{x}"` |
| `Byte` | Один байт | `b'a'` |
| `Bytes` | Массив байтов | `b"data"` |
| `BigInt` | Большое целое | `123456789N` |

Подчёркивания разрешены в числах: `1_000_000`, `0b1010_1010`

### Составные типы
```moonbit
// Массивы
let arr : Array[Int] = [1, 2, 3]
let fixed : FixedArray[Int] = [1, 2, 3]  // фиксированный размер

// Кортежи
let tuple : (Int, Bool, String) = (1, true, "text")
let first = tuple.0  // доступ по индексу

// Option
let opt : Int? = Some(42)
let none : Int? = None

// Result
let ok : Result[Int, String] = Ok(42)
let err : Result[Int, String] = Err("error")

// Ref (мутабельная ссылка)
let r : Ref[Int] = { val: 10 }
r.val = 20
```

---

## Функции

### Определение функций
```moonbit
// Обычная функция
fn add(x : Int, y : Int) -> Int {
  x + y
}

// Локальная функция (с выводом типов)
fn outer() -> Int {
  fn inc(x) { x + 1 }
  inc(5)
}

// Arrow function
[1, 2, 3].map(x => x * 2)
[1, 2, 3].each(fn { x => println(x) })
```

### Partial Application
```moonbit
fn add3(x : Int, y : Int, z : Int) -> Int { x + y + z }
let add10 = add3(10, _, _)  // частичное применение
add10(2, 3)  // = 15
```

### Labelled Arguments
```moonbit
fn greet(name~ : String, greeting~ : String) -> String {
  "\{greeting}, \{name}!"
}
greet(name="World", greeting="Hello")
greet(greeting="Hi", name~)  // name~ = name=name
```

### Optional Arguments
```moonbit
// С дефолтным значением
fn optional(x : Int, opt~ : Int = 42) -> Int { x + opt }
optional(1)  // = 43
optional(1, opt=10)  // = 11

// Без дефолта (становится Option)
fn maybe(x : Int, opt? : Int) -> Int {
  match opt {
    Some(v) => x + v
    None => x
  }
}
```

---

## Управляющие конструкции

### Условия
```moonbit
let result = if x > 0 { "positive" } else { "non-positive" }

// if как выражение
let abs = if x >= 0 { x } else { -x }
```

### Guard
```moonbit
guard condition else { return_value }
// продолжение выполнения если condition = true

guard let Some(x) = opt else { return None }
// извлечение значения или ранний return
```

### Match
```moonbit
match value {
  0 => "zero"
  1 | 2 => "one or two"
  n if n > 0 => "positive"
  _ => "other"
}
```

### While
```moonbit
while i > 0 {
  println(i)
  i = i - 1
}

// С else (выполняется при нормальном завершении)
while i > 0 {
  if found { break }
  i = i - 1
} else {
  println("not found")
}
```

### For (C-style)
```moonbit
for i = 0; i < 10; i = i + 1 {
  println(i)
}

// Несколько переменных
for i = 0, j = 10; i < j; i = i + 1, j = j - 1 {
  println((i, j))
}
```

### For-in
```moonbit
for x in array { println(x) }
for i, x in array { println("\{i}: \{x}") }
for k, v in map { println("\{k} => \{v}") }
```

### Loop (функциональный цикл)
```moonbit
loop (xs, acc) = (list, 0) {
  [] => acc  // break с результатом
  [x, ..rest] => continue (rest, acc + x)
}
```

### Defer
```moonbit
fn example() {
  defer println("cleanup 2")
  defer println("cleanup 1")
  println("work")
}
// Вывод: work, cleanup 1, cleanup 2
```

---

## Pattern Matching

### Простые паттерны
```moonbit
match x {
  0 => "zero"
  CONSTANT => "constant"  // именованная константа
  value => "captured: \{value}"
  _ => "wildcard"
}
```

### Паттерны массивов
```moonbit
match arr {
  [] => "empty"
  [x] => "single: \{x}"
  [x, y] => "pair"
  [x, ..rest] => "head and tail"
  [.., last] => "last element"
  [first, .., last] => "first and last"
}
```

### Range паттерны
```moonbit
match x {
  0..<10 => "0 to 9"
  10..=20 => "10 to 20 inclusive"
  _ => "other"
}
```

### Map паттерны
```moonbit
match map {
  { "key": value, .. } => value
  { "key"?: None, .. } => "no key"
  { "a": a, "b": b } => a + b
}
```

### Guard в паттернах
```moonbit
match x {
  Some(n) if n > 0 => "positive"
  Some(n) => "non-positive"
  None => "none"
}
```

### Is expression
```moonbit
if x is Some(v) && v > 0 { println(v) }
let valid = str is ['a'..='z', ..]  // начинается с буквы
```

---

## Пользовательские типы

### Struct
```moonbit
struct User {
  id : Int
  name : String
  mut email : String  // мутабельное поле
}

// Создание
let u = User::{ id: 1, name: "John", email: "j@example.com" }
let u = { id: 1, name: "John", email: "j@example.com" }  // сокращённо
let u = { id, name, email }  // ещё короче (переменные с теми же именами)

// Обновление
let u2 = { ..u, email: "new@example.com" }
u.email = "modified@example.com"  // мутация
```

### Tuple Struct
```moonbit
struct UserId(Int)
let id = UserId(42)
let UserId(value) = id  // деструктуризация
```

### Enum
```moonbit
// Простой enum
enum Color { Red, Green, Blue }

// С данными
enum Option[T] { None, Some(T) }
enum List[T] { Nil, Cons(T, List[T]) }

// С labelled полями
enum Shape {
  Circle(radius~ : Double)
  Rectangle(width~ : Double, height~ : Double)
}

// С числовыми значениями (для FFI)
enum Status {
  Ok = 0
  Error = 1
  Unknown = 255
}
```

### Type Alias
```moonbit
type Index = Int
type Callback = (Int) -> Unit
```

---

## Операторы

### Pipe оператор
```moonbit
// x |> f эквивалентно f(x)
5 |> add(3) |> multiply(2)

// С placeholder
x |> f(a, _, b)  // = f(a, x, b)
```

### Cascade оператор
```moonbit
// Для цепочки мутирующих методов
StringBuilder::new()
  ..write_string("hello")
  ..write_char(' ')
  ..write_string("world")
  .to_string()  // последний вызов без ..
```

### Spread оператор
```moonbit
let combined = [..arr1, 10, ..arr2]
let str = [..s1, ' ', ..s2]  // для строк тоже
```

---

## Методы и трейты

### Определение методов
```moonbit
fn Int::double(self : Int) -> Int {
  self * 2
}

fn List::length[T](self : List[T]) -> Int {
  match self {
    Nil => 0
    Cons(_, rest) => 1 + rest.length()
  }
}
```

### Traits
```moonbit
pub(open) trait Printable {
  print(Self) -> Unit
  print_twice(Self) -> Unit = _  // с дефолтной реализацией
}

// Дефолтная реализация
impl Printable with print_twice(self) {
  self.print()
  self.print()
}
```

### Реализация трейтов
```moonbit
impl Printable for Int with print(self) {
  println(self.to_string())
}

// С generic параметрами
impl[T : Show] Printable for Array[T] with print(self) {
  println(self.to_string())
}
```

### Derive
```moonbit
struct Point {
  x : Int
  y : Int
} derive(Eq, Compare, Show, Default, Hash)
```

### Встроенные трейты
```moonbit
trait Eq { op_equal(Self, Self) -> Bool }
trait Compare : Eq { compare(Self, Self) -> Int }  // -1, 0, 1
trait Hash { hash_combine(Self, Hasher) -> Unit }
trait Show { to_string(Self) -> String }
trait Default { default() -> Self }
```

### Operator Overloading
```moonbit
// Через трейты: Add, Sub, Mul, Div, Mod, Neg, BitAnd, BitOr, etc.
impl Add for Point with add(self, other) {
  { x: self.x + other.x, y: self.y + other.y }
}

// Через методы: op_get, op_set
fn MyArray::op_get(self : MyArray, i : Int) -> Int { ... }
fn MyArray::op_set(self : MyArray, i : Int, v : Int) -> Unit { ... }
```

### Trait Objects
```moonbit
// Динамический полиморфизм
let items : Array[&Printable] = [1, "hello", point]
for item in items {
  item.print()
}
```

---

## Обработка ошибок

### Определение ошибок
```moonbit
suberror DivisionByZero
suberror ParseError String
suberror ValidationError {
  InvalidFormat(String)
  OutOfRange(Int, Int)
}
```

### Выброс ошибок
```moonbit
fn divide(x : Int, y : Int) -> Int raise DivisionByZero {
  if y == 0 { raise DivisionByZero }
  x / y
}

// Без ошибок (явно)
fn safe_add(x : Int, y : Int) -> Int noraise {
  x + y
}
```

### Обработка ошибок
```moonbit
// try-catch
try {
  divide(10, 0)
} catch {
  DivisionByZero => 0
  _ => -1
} noraise {
  result => result
}

// Сокращённая форма
let result = divide(10, 2) catch { _ => 0 }

// Преобразование в Result
let result : Result[Int, Error] = try? divide(10, 0)

// Паника при ошибке
let value = try! divide(10, 2)  // паника если ошибка
```

### Error Polymorphism
```moonbit
fn map_err[T](arr : Array[T], f : (T) -> T raise?) -> Array[T] raise? {
  // f может бросать или не бросать ошибки
}
```

---

## Пакеты и модули

### Структура проекта
```
project/
├── moon.mod.json      # модуль
├── moon.pkg.json      # корневой пакет
├── src/
│   ├── moon.pkg.json
│   └── lib.mbt
└── test/
    ├── moon.pkg.json
    └── test.mbt
```

### Import
```json
// moon.pkg.json
{
  "import": [
    "user/project/package",
    { "path": "user/project/other", "alias": "other" }
  ]
}
```
```moonbit
// Использование
@package.function()
@other.function()
```

### Visibility
```moonbit
// Функции и переменные
fn private_fn() { }       // приватная (по умолчанию)
pub fn public_fn() { }    // публичная

// Типы
priv struct Hidden { }    // полностью скрыт
struct Abstract { }       // имя видно, структура скрыта
pub struct Readable { }   // только чтение извне
pub(all) struct Open { }  // полный доступ

// Трейты
priv trait Hidden { }
trait Abstract { }
pub trait Sealed { }
pub(open) trait Extensible { }  // можно реализовать извне
```

---

## FFI

### Wasm/Wasm-GC
```moonbit
// Импорт из хоста
fn cos(d : Double) -> Double = "math" "cos"

// Inline Wasm
extern "wasm" fn add(a : Int, b : Int) -> Int =
  #|(func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
```

### JavaScript
```moonbit
fn console_log(s : String) -> Unit = "console" "log"

extern "js" fn add(a : Int, b : Int) -> Int =
  #|(a, b) => a + b
```

### C (Native)
```moonbit
extern "C" fn puts(s : Bytes) -> Int = "puts"
```

### Type Mappings
| MoonBit | Wasm | JS | C |
|---------|------|-----|---|
| `Int` | `i32` | `number` | `int32_t` |
| `Int64` | `i64` | — | `int64_t` |
| `Double` | `f64` | `number` | `double` |
| `Bool` | `i32` | `boolean` | `int32_t` |
| `String` | `externref` | `string` | — |
| `Bytes` | — | `Uint8Array` | `uint8_t*` |

---

## Generics

### Параметры типов
```moonbit
fn identity[T](x : T) -> T { x }

enum List[T] { Nil, Cons(T, List[T]) }

struct Pair[A, B] { first : A, second : B }
```

### Trait Bounds
```moonbit
fn max[T : Compare](a : T, b : T) -> T {
  if a.compare(b) > 0 { a } else { b }
}

fn print_all[T : Show + Eq](items : Array[T]) -> Unit {
  for item in items { println(item.to_string()) }
}
```

---

## Итераторы

### Iter[T]
```moonbit
let iter = [1, 2, 3].iter()

// Методы
iter.filter(x => x > 0)
iter.map(x => x * 2)
iter.fold(init=0, fn(acc, x) { acc + x })
iter.collect()  // -> Array[T]
iter.each(fn(x) { println(x) })
iter.concat(other_iter)
```

### Цепочки
```moonbit
[1, 2, 3, 4, 5]
  .iter()
  .filter(x => x % 2 == 0)
  .map(x => x * x)
  .collect()  // [4, 16]
```

---

## Ссылки

- [Документация MoonBit](https://docs.moonbitlang.com/)
- [MoonBit Language](https://docs.moonbitlang.com/en/latest/language/)
- [GitHub](https://github.com/moonbitlang)
