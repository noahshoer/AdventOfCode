use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Instant,
};

use crate::{Res, read_input};

type Coord = i64;

#[derive(Clone, Copy)]
struct Point {
    x: Coord,
    y: Coord,
}

impl std::str::FromStr for Point {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(',').collect();
        Ok(Point {
            x: parts[0].parse()?,
            y: parts[1].parse()?,
        })
    }
}

fn diff(p1: Coord, p2: Coord) -> Coord {
    (p1 - p2).abs() + 1
}
fn area(p1: &Point, p2: &Point) -> Coord {
    diff(p1.x, p2.x) * diff(p1.y, p2.y)
}

type BoundGrid = Vec<Vec<Option<usize>>>;

struct Bounds {
    up: BoundGrid,
    down: BoundGrid,
    left: BoundGrid,
    right: BoundGrid,
}

impl Bounds {
    fn new(grid: &[Vec<bool>]) -> Self {
        let w = grid.len();
        let h = grid[0].len();

        let mut up = vec![vec![None; h]; w];
        let mut down = vec![vec![None; h]; w];

        for x in 0..w {
            let mut last = None;
            for y in 0..h {
                if grid[x][y] {
                    last = Some(y);
                }
                up[x][y] = last;
            }

            last = None;
            for y in (0..h).rev() {
                if grid[x][y] {
                    last = Some(y);
                }
                down[x][y] = last;
            }
        }

        let mut left = vec![vec![None; h]; w];
        let mut right = vec![vec![None; h]; w];

        for y in 0..h {
            let mut last = None;
            for x in 0..w {
                if grid[x][y] {
                    last = Some(x);
                }
                left[x][y] = last;
            }

            last = None;
            for x in (0..w).rev() {
                if grid[x][y] {
                    last = Some(x);
                }
                right[x][y] = last;
            }
        }

        Self {
            up,
            down,
            left,
            right,
        }
    }
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let points: Vec<Point> = read_input(path, |s| s.parse().unwrap())?;

    let start = Instant::now();
    let n = points.len();
    let mut areas: Vec<i64> = Vec::with_capacity(n * (n - 1) / 2);

    for i in 0..n {
        for j in (i + 1)..n {
            areas.push(area(&points[i], &points[j]));
        }
    }

    areas.sort_by(|a, b| b.cmp(a));

    let duration = start.elapsed();
    println!("puzzle_one took: {duration:?}");
    Ok(areas[0])
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let mut points: Vec<Point> = read_input(path, |s| s.parse().unwrap())?;
    let start = Instant::now();
    points.push(points[0]);
    let n = points.len();

    let (xmap, ymap) = compress_points(&mut points);

    let grid = mark_tiles(&mut points, &xmap, &ymap);

    let n = n - 1;
    let mut areas: Vec<i64> = Vec::with_capacity(n * (n - 1) / 2);
    let bounds = Bounds::new(&grid);

    for i in 0..n {
        for j in (i + 1)..n {
            if is_in_grid(&bounds, &points[i], &points[j], &xmap, &ymap) {
                areas.push(area(&points[i], &points[j]));
            }
        }
    }
    areas.sort_by(|a, b| b.cmp(a));
    let duration = start.elapsed();
    println!("puzzle_two took: {duration:?}");
    Ok(areas[0])
}

fn compress_points(points: &mut [Point]) -> (HashMap<Coord, usize>, HashMap<Coord, usize>) {
    let mut x: HashSet<Coord> = HashSet::new();
    let mut y: HashSet<Coord> = HashSet::new();

    for point in points.iter() {
        x.insert(point.x);
        y.insert(point.y);
    }

    let mut x: Vec<Coord> = x.into_iter().collect();
    let mut y: Vec<Coord> = y.into_iter().collect();

    x.sort();
    y.sort();

    let xmap: HashMap<Coord, usize> = x.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let ymap: HashMap<Coord, usize> = y.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    (xmap, ymap)
}

fn mark_tiles(
    points: &mut [Point],
    xmap: &HashMap<Coord, usize>,
    ymap: &HashMap<Coord, usize>,
) -> Vec<Vec<bool>> {
    let n = points.len();
    let mut grid: Vec<Vec<bool>> = vec![vec![false; ymap.len()]; xmap.len()];

    for i in 0..n {
        let curr = &points[i];
        let next = &points[(i + 1) % (n - 1)];

        let (currx, curry) = (xmap[&curr.x], ymap[&curr.y]);
        let (nextx, nexty) = (xmap[&next.x], ymap[&next.y]);

        grid[currx][curry] = true;

        fill_green_tiles(&mut grid, currx, curry, nextx, nexty);
    }

    grid
}

#[allow(clippy::needless_range_loop)]
fn fill_green_tiles(
    grid: &mut [Vec<bool>],
    currx: usize,
    curry: usize,
    nextx: usize,
    nexty: usize,
) {
    for x in currx.min(nextx)..currx.max(nextx) {
        grid[x][curry] = true;
    }

    for y in curry.min(nexty)..curry.max(nexty) {
        grid[currx][y] = true;
    }
}

#[allow(clippy::needless_range_loop)]
fn is_in_grid(
    grid: &Bounds,
    p1: &Point,
    p2: &Point,
    xmap: &HashMap<Coord, usize>,
    ymap: &HashMap<Coord, usize>,
) -> bool {
    let (p1x, p1y) = (xmap[&p1.x], ymap[&p1.y]);
    let (p2x, p2y) = (xmap[&p2.x], ymap[&p2.y]);

    let (x_bot, x_top) = (p1x.min(p2x), p1x.max(p2x));
    let (y_bot, y_top) = (p1y.min(p2y), p1y.max(p2y));

    for x in x_bot..=x_top {
        if grid.up[x][y_bot].is_none() || grid.down[x][y_top].is_none() {
            return false;
        }
    }

    for y in y_bot..=y_top {
        if grid.left[x_bot][y].is_none() || grid.right[x_top][y].is_none() {
            return false;
        }
    }

    true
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
