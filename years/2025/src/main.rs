use std::{env, path::PathBuf};

use aoc_2025::run_day;
use aoc::Res;

/// Usage: `cargo run -p aoc_2025 -- <day>`, e.g. `cargo run -p aoc_2025 -- 12`.
fn main() -> Res<()> {
    let day: u8 = env::args()
        .nth(1)
        .ok_or("usage: aoc_2025 <day>")?
        .parse()?;

    let input = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("Day{day}.txt"));

    let (part_one, part_two) = run_day(day, &input)?;
    println!("Puzzle 1 Solution is: {part_one}");
    println!("Puzzle 2 Solution is: {part_two}");
    Ok(())
}
