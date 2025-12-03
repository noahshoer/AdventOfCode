use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;

pub fn read_input(path: &PathBuf) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

pub mod day_one;
