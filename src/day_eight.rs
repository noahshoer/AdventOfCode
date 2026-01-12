use std::path::PathBuf;

use crate::{DisjointSet, Res, read_input};

type Coord = i128;
type Point = (Coord, Coord, Coord);

#[derive(Debug)]
struct NodeDist {
    dist: Coord,
    start: usize,
    end: usize,
}

impl NodeDist {
    fn new(dist: Coord, start: usize, end: usize) -> Self {
        Self { dist, start, end }
    }
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let coords: Vec<Point> = read_input(path, |s| parse_coord(&s))?;

    let mut ds = DisjointSet::new(coords.len());
    let distances = build_distance(&coords);

    for dist in distances.iter().take(10) {
        ds.union(dist.start, dist.end);
    }

    let mut counts = vec![0; coords.len()];
    for i in 0..coords.len() {
        let root = ds.find(i);
        counts[root] += 1;
    }

    let mut sizes: Vec<_> = counts.into_iter().filter(|&x| x > 0).collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let count = sizes[0] * sizes[1] * sizes[2];

    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let coords: Vec<Point> = read_input(path, |s| parse_coord(&s))?;

    let mut ds = DisjointSet::new(coords.len());
    let distances = build_distance(&coords);

    let penult: &Point;
    let last: &Point;
    for dist in distances {
        ds.union(dist.start, dist.end);
        if ds.sets == 1 {
            penult = &coords[dist.start];
            last = &coords[dist.end];
            return Ok((penult.0 * last.0) as i64);
        }
    }

    Err("Circuit not connected".into())
}

fn parse_coord(s: &str) -> Point {
    let parts: Vec<Coord> = s.split(',').map(|x| x.parse().unwrap()).collect();
    (parts[0], parts[1], parts[2])
}

fn build_distance(coords: &[Point]) -> Vec<NodeDist> {
    let n = coords.len();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);

    for i in 0..n {
        for j in (i + 1)..n {
            edges.push(NodeDist::new(distance(&coords[i], &coords[j]), i, j));
        }
    }

    edges.sort_by_key(|e| e.dist);
    edges
}

fn distance(a: &Point, b: &Point) -> Coord {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let dz = a.2 - b.2;
    dx * dx + dy * dy + dz * dz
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
