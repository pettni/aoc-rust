# Advent-of-code solutions in Rust

## Running

These require personal puzzle inputs under 'data_{yyyy}/{dd}.txt'

```
## Run specific day
cargo run -r -- run -y 2026 -d 01

## Benchmark all solutions for given year
cargo run -r -- run-all -y 2026 --benchmark
```

## Testing
```
# Run library and test case tests
cargo test

# Test a specific day only
cargo test sol2026::day_01

# Test actual solutions (requires test data)
cargo test -- --ignored
```

## Missing solutions

|Year | Problem | Description |
|----:|:--------|-------------|
|2024 | 24b     | Logic gates graph analysis problem |
|2025 | 12      | Exhaustive tetris |


## Suboptimal solutions

|Year | Problem | Description |
|----:|:--------|-------------|
|2026 | 9b      | Use a DSA to iterate on leaves (open path segments) and detect loops |

