# Advent-of-code solutions in Rust

## Running

These require personal puzzle inputs under 'data_{yyyy}/{dd}.txt'

```
## Run specific day
cargo run -r -- run -y 2026 -d 01

## Benchmark all solutions for given year
cargo run -r -- run-all -y 2026 --benchmark
```

## Registering a day

Declare the module in the year's `mod.rs` and add `register_day!(day_01)`
to `ALL` in day order. Each day exposes `parse`, `part_a` and `part_b`.
The runner passes a reference to the parsed value to each part. The value
can borrow from the input, as in [2026 Day 8](src/sol2026/day_08.rs).
Benchmarks time parsing separately and reuse one parsed value for all
iterations of both parts.

## Testing
```
# Run library and test case tests
cargo test

# Test a specific day only
cargo test sol2026::day_01

# Test one day with personal input
cargo test --release sol2026::day_01 -- --ignored

# Test all days with personal inputs
cargo test --release -- --ignored
```

## Missing solutions

|Year | Problem | Description |
|----:|:--------|-------------|
|2024 | 24b     | Logic gates graph analysis problem |


## Suboptimal solutions

|Year | Problem | Description |
|----:|:--------|-------------|
|2026 | 9b      | Use a DSA to iterate on leaves (open path segments) and detect loops |

