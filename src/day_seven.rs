use std::path::PathBuf;

use crate::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s.chars().collect::<Vec<char>>())?;
    let mut split_count: i64 = 0;
    let mut beam_count: Vec<i32> = vec![0; values[0].len()];

    beam_count[values[0].iter().position(|&s| s == 'S').unwrap()] = 1;

    for value in values.iter().skip(1) {
        for (idx, &op) in value.iter().enumerate() {
            if op == '.' || beam_count[idx] == 0 {
                continue;
            }
            if idx < value.len() - 1 {
                beam_count[idx + 1] += 1;
            }
            if idx > 0 {
                beam_count[idx - 1] += 1;
            }
            beam_count[idx] = 0;
            split_count += 1;
        }
    }

    Ok(split_count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s.chars().collect::<Vec<char>>())?;
    let mut beam_count: Vec<i64> = vec![0; values[0].len()];

    beam_count[values[0].iter().position(|&s| s == 'S').unwrap()] = 1;

    for value in values.iter().skip(1) {
        for (idx, &op) in value.iter().enumerate() {
            if op == '.' || beam_count[idx] == 0 {
                continue;
            }
            if idx < value.len() - 1 {
                beam_count[idx + 1] += beam_count[idx];
            }
            if idx > 0 {
                beam_count[idx - 1] += beam_count[idx];
            }
            beam_count[idx] = 0;
        }
    }

    let total_beams: i64 = beam_count.iter().sum();
    Ok(total_beams)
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
