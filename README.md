# Advent of Code

My [Advent of Code](https://adventofcode.com) solutions in Rust.

## Layout

```text
2026/
  src/lib.rs          shared helpers (input loading)
  src/bin/dayNN.rs    one binary per day
  input/dayNN.txt     puzzle input (gitignored)
```

## Usage

```sh
cargo run -p aoc-2026 --bin day01            # run a day
cargo run -p aoc-2026 --bin day01 --release  # faster, for heavy days
cargo test -p aoc-2026 --bin day01           # run the example tests
```

New day: copy `2026/src/bin/day01.rs` to `dayNN.rs` and change the number in `read_input`.
