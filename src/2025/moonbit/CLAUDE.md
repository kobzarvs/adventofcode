# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Advent of Code 2025 solutions written in MoonBit language. Each day's puzzle is a separate package under `task_XX/`.

## Build Commands

```bash
# Run all solutions
moon run cmd/main

# Run tests for all tasks
moon test

# Run tests for specific task
moon test task_01

# Check code without running
moon check

# Clean build artifacts
moon clean
```

## Project Structure

```
aoc2025/
├── moon.mod.json          # Module config (name: "aoc2025")
├── cmd/main/              # Entry point - runs all tasks
│   ├── main.mbt
│   └── moon.pkg.json      # imports task packages
├── task_01/               # Day 1 solution
│   ├── solution.mbt       # solve() and solve2() functions
│   ├── solution_test.mbt  # Tests using inspect()
│   ├── dataset.txt        # Puzzle input (raw text)
│   ├── dataset_embed.mbt  # Auto-generated from dataset.txt
│   └── moon.pkg.json      # pre-build config for embed
├── mblang.md              # MoonBit language reference
└── mbstdlib.md            # MoonBit stdlib reference
```

## Adding New Tasks

1. Create `task_XX/` directory
2. Add `moon.pkg.json` with pre-build embed config:
```json
{
  "pre-build": [
    {
      "input": "dataset.txt",
      "output": "dataset_embed.mbt",
      "command": ":embed -i $input -o $output --text --name dataset_raw"
    }
  ]
}
```
3. Create `solution.mbt` with:
   - `parse_dataset(raw: String) -> Array[String]` to parse embedded data
   - `pub let puzzle_input` - parsed dataset
   - `pub fn solve(...)` - Part 1 solution
   - `pub fn solve2(...)` - Part 2 solution
4. Create `solution_test.mbt` with tests using `inspect(result, content="expected")`
5. Add import to `cmd/main/moon.pkg.json`

## MoonBit Conventions

- Use `priv enum` and `priv struct` for internal types
- Use `pub fn` only for exported API (solve, solve2)
- Tests use `inspect(value, content="expected")` pattern
- String character access: `s.code_unit_at(i).to_int()`
- Char to string: `c.unsafe_to_char().to_string()`

## Reference

- `mblang.md` - MoonBit language reference (types, functions, control flow, traits, errors, FFI)
- `mbstdlib.md` - MoonBit standard library reference (collections, I/O, JSON)
