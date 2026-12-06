use std::path::PathBuf;

use aoc::{Res, read_input};

const WAYPOINTS: [u8; 6] = *b"roygbv";

fn idx(b: u8) -> usize {
    WAYPOINTS.iter().position(|&w| w == b).unwrap()
}

fn dist(from: u8, to: u8) -> i64 {
    let n = WAYPOINTS.len();
    ((idx(to) + n - idx(from) - 1) % n + 1) as i64
}

fn path_length(program: &[u8]) -> i64 {
    std::iter::once(&b'r')
        .chain(program)
        .zip(program)
        .map(|(&a, &b)| dist(a, b))
        .sum()
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values: Vec<u8> = read_input(path, |s| s.into_bytes())?
        .into_iter()
        .next()
        .unwrap();

    Ok(path_length(&values))
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let mut values: Vec<u8> = read_input(path, |s| s.into_bytes())?
        .into_iter()
        .next()
        .unwrap();

    let sort_order: &[u8; 6] = b"rvbgyo";
    values.sort_by_key(|&b| sort_order.iter().position(|&w| w == b).unwrap());

    Ok(path_length(&values))
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure() {
        let res = path_length(b"vvvvvv");
        assert_eq!(res, 35);
    }
}
