use std::path::PathBuf;

use aoc::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let tree_grid: Vec<Vec<u8>> = read_input(path, |s| s.into_bytes())?;
    let mut count: i64 = 0;

    let num_rows = tree_grid.len();
    let num_cols = tree_grid[0].len();

    for (i, row) in tree_grid.iter().enumerate() {
        for (j, _) in row.iter().enumerate() {
            if tree_grid[i][j] != b'#' {
                continue;
            }
            for loc_i in (i + 1)..num_rows {
                if tree_grid[loc_i][j] == b'.' {
                    continue;
                }
                let right = j + loc_i - i;
                if right > num_cols {
                    break;
                }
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

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let tree_grid: Vec<Vec<u8>> = read_input(path, |s| s.into_bytes())?;
    let mut count: i64 = 0;

    let n = tree_grid.len() as i32;
    let num_points = n * n as i32;

    for p in 0..num_points {
        let (px, py) = (p / n, p % n);
        if tree_grid[px as usize][py as usize] == b'.' {
            continue;
        }
        for q in 0..num_points {
            if p == q {
                continue;
            }
            let (qx, qy) = (q / n, q % n);
            if tree_grid[qx as usize][qy as usize] == b'.' {
                continue;
            }
            let (dx, dy) = (qx - px, qy - py);

            let (rx, ry) = (px - dy, py + dx);
            if rx < 0 || rx > (n - 1) || ry < 0 || ry > (n - 1) {
                continue;
            }
            if tree_grid[rx as usize][ry as usize] == b'.' {
                continue;
            }

            let (sx, sy) = (qx - dy, qy + dx);
            if sx < 0 || sx > (n - 1) || sy < 0 || sy > (n - 1) {
                continue;
            }

            count += if tree_grid[sx as usize][sy as usize] == b'#' {
                1
            } else {
                0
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
