# Advent of Code

My [Advent of Code](https://adventofcode.com) solutions in Rust.

## Layout

A Cargo workspace with one crate per year. Every day is its own binary.

```
aoc2026/
  Cargo.toml
  src/bin/day01.rs   # solution
  data/day01.txt     # puzzle input
```

Shared settings (version, default edition, dependency versions) live in the root `Cargo.toml`.

## Running

Solutions read their input from `data/dayNN.txt` relative to the working directory, so run them from the year's directory:

```sh
cd aoc2026
cargo aoc day12              # alias for: cargo run --release --bin day12
```

Build everything from the root:

```sh
cargo build --workspace
```
