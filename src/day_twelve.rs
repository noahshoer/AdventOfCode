use std::{collections::HashSet, fs, path::PathBuf, str::Lines, time::Instant};

use crate::{Res, read_input};

type Cell = (i32, i32);
type Shape = Vec<Cell>;

struct ShapeOrientations {
    orientations: Vec<Shape>,
    area: i32,
}

impl ShapeOrientations {
    fn new(lines: &mut Lines<'_>, shape_height: usize) -> Self {
        let shape = parse_shape(lines, shape_height);
        let area = shape.len() as i32;
        let orientations = generate_orientations(shape);
        Self { orientations, area }
    }
}

fn collect_shapes(
    lines: &mut Lines<'_>,
    num_shapes: usize,
    shape_height: usize,
) -> Res<Vec<ShapeOrientations>> {
    let mut shapes: Vec<ShapeOrientations> = Vec::with_capacity(num_shapes);

    for i in 0..num_shapes {
        shapes.push(ShapeOrientations::new(lines, shape_height));
        println!("Shape {i} has area {}", shapes[i].area);
    }

    Ok(shapes)
}

fn parse_shape(lines: &mut Lines<'_>, shape_height: usize) -> Shape {
    let mut cells = Vec::new();

    let _idx_line = lines.next();
    let mut y = 0;
    while y < shape_height {
        let row = lines.next().unwrap();
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                cells.push((x as i32, y as i32));
            }
        }
        y += 1;
    }
    let _whitespace = lines.next();
    cells
}

fn normalize(cells: &mut [Cell]) {
    let min_x = *cells.iter_mut().map(|(x, _)| x).min().unwrap();
    let min_y = *cells.iter_mut().map(|(_, y)| y).min().unwrap();

    for (x, y) in cells.iter_mut() {
        *x -= min_x;
        *y -= min_y;
    }

    cells.sort_unstable();
}

fn rotate(cells: &[Cell]) -> Shape {
    cells.iter().map(|&(x, y)| (y, -x)).collect()
}

fn flip(cells: &[Cell]) -> Shape {
    cells.iter().map(|&(x, y)| (-x, y)).collect()
}

fn add_rotations(shape: &Shape, seen: &mut HashSet<Shape>, result: &mut Vec<Shape>) {
    let mut current = shape.clone();
    for _ in 0..4 {
        let mut norm = current.clone();
        normalize(&mut norm);

        if seen.insert(norm.clone()) {
            result.push(norm);
        }

        current = rotate(&current);
    }
}

fn generate_orientations(shape: Shape) -> Vec<Shape> {
    let mut seen: HashSet<Shape> = HashSet::new();
    let mut result = Vec::new();

    add_rotations(&shape, &mut seen, &mut result);

    let shape = flip(&shape);
    add_rotations(&shape, &mut seen, &mut result);

    result
}

#[derive(Debug)]
struct Grid {
    width: i32,
    height: i32,
    cells: Vec<bool>,
    free_cells: i32,
    to_place: Vec<usize>,
}

impl Grid {
    fn new(width: i32, height: i32, to_place: Vec<usize>) -> Self {
        Self {
            width,
            height,
            cells: vec![false; (width * height) as usize],
            free_cells: width * height,
            to_place,
        }
    }

    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    fn cell_is_free(&self, x: i32, y: i32) -> bool {
        !self.cells[self.idx(x, y)]
    }

    fn set_cell(&mut self, x: i32, y: i32, set: bool) {
        let idx = self.idx(x, y);
        self.cells[idx] = set;
    }

    fn can_place(&self, shape: &[Cell], x1: i32, y1: i32) -> bool {
        for (dx, dy) in shape {
            let x = x1 + dx;
            let y = y1 + dy;

            if x < 0 || y < 0 || x >= self.width || y >= self.height {
                return false;
            }

            if !self.cell_is_free(x, y) {
                return false;
            }
        }

        true
    }

    fn place(&mut self, shape: &[Cell], x1: i32, y1: i32, set: bool) {
        for (dx, dy) in shape {
            self.set_cell(x1 + dx, y1 + dy, set);
        }
    }

    fn solve(&mut self, shapes: &[ShapeOrientations]) -> bool {
        if self.to_place.is_empty() {
            return true;
        }

        let remaining_area: i32 = self.to_place.iter().map(|&c| shapes[c].area).sum();

        if remaining_area > self.free_cells {
            return false;
        }

        let shape_idx = self.to_place.pop().unwrap();
        let shape = &shapes[shape_idx];

        for orientation in &shape.orientations {
            for y in 0..self.height {
                for x in 0..self.width {
                    if self.can_place(orientation, x, y) {
                        self.place(orientation, x, y, true);
                        self.free_cells -= shape.area;

                        if self.solve(shapes) {
                            return true;
                        }

                        self.place(orientation, x, y, false);
                        self.free_cells += shape.area;
                    }
                }
            }
        }

        self.to_place.push(shape_idx);
        false
    }

    fn is_satisfied_by(&mut self, shapes: &[ShapeOrientations]) -> bool {
        let total_area: i32 = self.to_place.iter().map(|&c| shapes[c].area).sum();

        if total_area > (self.height * self.width) {
            return false;
        }

        self.to_place.sort_by_key(|&i| shapes[i].orientations.len());

        self.solve(shapes)
    }
}

fn expand_counts(counts: &[usize]) -> Vec<usize> {
    let mut result = Vec::new();
    for (i, &c) in counts.iter().enumerate() {
        for _ in 0..c {
            result.push(i);
        }
    }
    result
}

impl std::str::FromStr for Grid {
    type Err = std::num::ParseIntError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (dims_part, counts_part) = line.split_once(':').unwrap();

        let mut dims = dims_part.split('x').map(|s| s.parse().unwrap());
        let width = dims.next().unwrap();
        let height = dims.next().unwrap();

        let counts: Vec<usize> = counts_part
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let to_place = expand_counts(&counts);

        Ok(Self::new(width, height, to_place))
    }
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let input = fs::read_to_string(path)?;
    let mut lines = input.lines();
    let start = Instant::now();

    let shapes = collect_shapes(&mut lines, 6, 3)?;

    let mut count = 0;
    for line in lines {
        let mut grid: Grid = line.parse()?;

        if grid.is_satisfied_by(&shapes) {
            count += 1;
        }
    }

    let duration = start.elapsed();
    println!("puzzle_one took: {duration:?}");
    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s)?;
    let mut count: i64 = 0;

    for _value in values {
        count += 1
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
