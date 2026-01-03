use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;

pub type Res<T> = Result<T, Box<dyn Error>>;

pub fn read_input<T, F>(path: &PathBuf, mut parse: F) -> io::Result<Vec<T>>
where
    F: FnMut(String) -> T,
{
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.map(&mut parse)).collect()
}

pub mod day_eight;
pub mod day_eleven;
pub mod day_five;
pub mod day_four;
pub mod day_nine;
pub mod day_one;
pub mod day_seven;
pub mod day_six;
pub mod day_ten;
pub mod day_three;
pub mod day_twelve;
pub mod day_two;
