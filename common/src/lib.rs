use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;

pub type Res<T> = Result<T, Box<dyn Error>>;

/// Declares the day modules for a year and generates `run_day`, which runs both
/// puzzles for a day and returns their solutions as strings.
///
/// Usage: `aoc::days! { 1 => day01, 2 => day02, }` in a year's `lib.rs`.
#[macro_export]
macro_rules! days {
    ($($num:literal => $module:ident),* $(,)?) => {
        $(pub mod $module;)*

        /// Runs both puzzles for `day` against `input`, returning (part one, part two).
        pub fn run_day(day: u8, input: &::std::path::PathBuf) -> $crate::Res<(String, String)> {
            let solutions = match day {
                $($num => (
                    $module::puzzle_one(input)?.to_string(),
                    $module::puzzle_two(input)?.to_string(),
                ),)*
                _ => return Err(format!("No solution for day {day}").into()),
            };
            Ok(solutions)
        }
    };
}

pub fn read_input<T, F>(path: &PathBuf, mut parse: F) -> io::Result<Vec<T>>
where
    F: FnMut(String) -> T,
{
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.map(&mut parse)).collect()
}

pub struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<i64>,
    pub sets: usize,
}

impl DisjointSet {
    pub fn new(num_elems: usize) -> Self {
        Self {
            parent: (0..num_elems).collect(),
            size: vec![1; num_elems],
            sets: num_elems,
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    pub fn union(&mut self, x: usize, y: usize) {
        let mut root_x = self.find(x);
        let mut root_y = self.find(y);

        if root_x == root_y {
            return;
        }

        if self.size[root_x] < self.size[root_y] {
            std::mem::swap(&mut root_x, &mut root_y);
        }
        self.parent[root_y] = root_x;
        self.size[root_x] += self.size[root_y];
        self.sets -= 1;
    }
}
