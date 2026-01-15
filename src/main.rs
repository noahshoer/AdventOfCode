use advent_of_code_2025::Res;
use std::path::PathBuf;

#[allow(unused_imports)]
use advent_of_code_2025::day_nine::{puzzle_one, puzzle_two};

fn main() -> Res<()> {
    let day = "9";
    let mut inputs_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    inputs_root.push("src");
    inputs_root.push("inputs");

    let puzzle1_file = format!("Day{}.txt", day);
    let puzzle1_in = inputs_root.join(&puzzle1_file);
    println!("Puzzle 1 Solution is: {}", puzzle_one(&puzzle1_in)?);

    println!("Puzzle 2 Solution is: {}", puzzle_two(&puzzle1_in)?);
    // 803905520 --> too low
    Ok(())
}
