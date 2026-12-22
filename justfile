# List available recipes
default:
    @just --list

# Run a single puzzle, e.g. `just run 2024 1` or `just run 2024 01`
run year day:
    #!/usr/bin/env bash
    set -euo pipefail
    day=$(printf "day%02d" "$((10#{{day}}))")
    cd "aoc{{year}}"
    cargo run --release --quiet -p "aoc{{year}}" --bin "$day"

# Run all puzzles, or all puzzles of one year: `just all` / `just all 2024`
all year="":
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -n "{{year}}" ]; then years="aoc{{year}}"; else years=$(ls -d aoc*/ | tr -d /); fi
    for y in $years; do
        for f in "$y"/src/bin/day*.rs; do
            day=$(basename "$f" .rs)
            echo "=== ${y#aoc} $day ==="
            (cd "$y" && cargo run --release --quiet -p "$y" --bin "$day")
        done
    done
