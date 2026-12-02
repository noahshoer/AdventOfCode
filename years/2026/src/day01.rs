use std::{collections::HashMap, path::PathBuf};

use aoc::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values: Vec<i64> = read_input(path, |s| s.parse().unwrap())?;
    let mut count: i64 = 1;

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    for (key, _) in sorted.iter().take(3) {
        count *= **key;
    }
    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let values: Vec<i64> = read_input(path, |s| s.parse().unwrap())?;
    let mut count: i64 = 1;

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    for (key, _) in sorted.iter().take(3) {
        count *= **key;
    }
    Ok(count)
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure() {
        assert_eq!(1, 1);
    }
}
