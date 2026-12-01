# Advent of Code

Cargo workspace with one crate per year. Each year is a library with one module per day and a small runner binary.

```
common/              aoc crate: shared helpers (Res, read_input, DisjointSet) and the days! macro
templates/day.rs     starting point for a new day
years/2025/         aoc_2025 crate (days 01-12)
years/2026/         aoc_2026 crate (in progress)
```

Puzzle inputs live in `years/<year>/inputs/Day<N>.txt` and are git-ignored.

## Running a day

```powershell
cargo run -p aoc_2025 -- 12
cargo run -p aoc_2026 -- 1
```

## Adding a day

1. Copy `templates/day.rs` to `years/<year>/src/dayNN.rs`.
2. Add `NN => dayNN,` to the `aoc::days! { ... }` list in `years/<year>/src/lib.rs`. This declares the module and wires it into `run_day`.
3. Put the input in `years/<year>/inputs/DayN.txt`.

## Adding a year

Create `years/<year>/` with:

- a `Cargo.toml` (copy an existing one and change the name),
- a `src/lib.rs` containing `aoc::days! { ... }` with the day list,
- a `src/main.rs` (copy an existing one and change the crate name).

The `years/*` glob in the root `Cargo.toml` picks it up automatically.
