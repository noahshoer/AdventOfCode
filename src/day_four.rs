use std::path::PathBuf;

use crate::{Res, read_input};

const NEIGHBORS: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let mut values = read_input(path, |s| s.into_bytes())?;
    let count = process_rolls(&mut values);

    Ok(count)
}

pub fn is_neighbor(i: isize, j: isize, imax: usize, jmax: usize) -> bool {
    i >= 0 && j >= 0 && i < (imax as isize) && j < (jmax as isize)
}

pub fn process_rolls(rolls: &mut [Vec<u8>]) -> i64 {
    let num_rows = rolls.len();
    let num_cols = rolls[0].len();
    let mut count = 0;

    let mut to_remove: Vec<(usize, usize)> = Vec::new();
    for i in 0..num_rows {
        for j in 0..num_cols {
            if rolls[i][j] != b'@' {
                continue;
            }
            let mut num_neighbors = 0;
            for (di, dj) in NEIGHBORS {
                let x = i as isize + di;
                let y = j as isize + dj;
                if is_neighbor(x, y, num_rows, num_cols) && rolls[x as usize][y as usize] == b'@' {
                    num_neighbors += 1;
                }
            }

            if num_neighbors < 4 {
                to_remove.push((i, j));
                count += 1;
            }
        }
    }

    for (i, j) in to_remove {
        rolls[i][j] = b'.';
    }

    count
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let mut values = read_input(path, |s| s.into_bytes())?;

    let mut total = 0;
    loop {
        let count = process_rolls(&mut values);
        if count == 0 {
            break;
        }

        total += count;
    }

    Ok(total)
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
