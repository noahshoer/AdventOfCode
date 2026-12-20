use std::path::PathBuf;

use aoc::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let tree_grid: Vec<Vec<u8>> = read_input(path, |s| s.into_bytes())?;
    let mut count: i64 = 0;

    let num_rows = tree_grid.len();
    let num_cols = tree_grid[0].len();

    for i in 0..num_cols {
        for j in 0..num_rows {
            if tree_grid[i][j] != b'#' {
                continue;
            }
            for loc_i in (i + 1)..num_rows {
                if tree_grid[loc_i][j] == b'.' {
                    continue;
                }
                let right = j + loc_i - i;
                if right < num_cols
                    && tree_grid[i][right] == b'#'
                    && tree_grid[loc_i][right] == b'#'
                {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

fn is_corner(x: i32, y: i32, max: i32, grid: &[Vec<u8>]) -> bool {
    if x < 0 || x >= max || y < 0 || y >= max {
        return false;
    }
    return grid[x as usize][y as usize] == b'#';
}
pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let tree_grid: Vec<Vec<u8>> = read_input(path, |s| s.into_bytes())?;
    let mut count: i64 = 0;

    let n = tree_grid.len() as i32;
    let corners: Vec<(i32, i32)> = tree_grid
        .concat()
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            if *x == b'#' {
                Some((i as i32 / n, i as i32 % n))
            } else {
                None
            }
        })
        .collect();

    for &p in &corners {
        for &q in &corners {
            if p == q {
                continue;
            }
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);

            let (rx, ry) = (p.0 - dy, p.1 + dx);
            if !is_corner(rx, ry, n, &tree_grid) {
                continue;
            }

            let (sx, sy) = (q.0 - dy, q.1 + dx);
            if is_corner(sx, sy, n, &tree_grid) {
                count += 1;
            }
        }
    }
    Ok(count / 4)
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
