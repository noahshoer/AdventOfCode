use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;

pub type Res<T> = Result<T, Box<dyn Error>>;

pub fn read_input(path: &PathBuf) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

pub mod day_one;
pub mod day_three;
pub mod day_two;
