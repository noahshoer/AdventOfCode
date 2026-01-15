use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::PathBuf;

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

pub type Res<T> = Result<T, Box<dyn Error>>;

pub fn read_input<T, F>(path: &PathBuf, mut parse: F) -> io::Result<Vec<T>>
where
    F: FnMut(String) -> T,
{
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.map(&mut parse)).collect()
}

struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<i64>,
    sets: usize,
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
