use std::path::PathBuf;

use crate::{Res, read_input};

struct Problem {
    op: String,
    operands: Vec<i64>,
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s)?;

    let rows: Vec<Vec<&str>> = values
        .iter()
        .map(|line| line.split_whitespace().collect())
        .collect();

    let op_row = rows.len() - 1;
    let columns: Vec<Problem> = (0..rows[0].len())
        .map(|c_idx| -> Res<Problem> {
            let op = rows[op_row][c_idx].to_string();
            let operands = rows[..op_row]
                .iter()
                .map(|r| r[c_idx].parse::<i64>())
                .collect::<Result<Vec<i64>, _>>()?;
            Ok(Problem { op, operands })
        })
        .collect::<Result<Vec<_>, _>>()?;

    let count = columns
        .iter()
        .map(|p| match p.op.as_str() {
            "+" => p.operands.iter().sum(),
            "*" => p.operands.iter().product(),
            _ => 0,
        })
        .sum();

    Ok(count)
}

// Note: op is always left aligned
pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s.chars().collect::<Vec<char>>())?;
    let op_row = values.len() - 1;

    let mut problems: Vec<Problem> = Vec::new();
    let mut operands: Vec<i64> = Vec::new();
    for idx in (0..values[0].len()).rev() {
        let op = values[op_row][idx];
        let val: String = values[..op_row]
            .iter()
            .filter(|c| !c[idx].is_whitespace())
            .map(|c| c[idx])
            .collect();

        if !val.is_empty() {
            operands.push(val.parse()?);
        }
        if !op.is_whitespace() {
            problems.push(Problem {
                op: op.to_string(),
                operands: std::mem::take(&mut operands),
            });
        }
    }

    let count = problems
        .iter()
        .map(|p| match p.op.as_str() {
            "+" => p.operands.iter().sum(),
            "*" => p.operands.iter().product(),
            _ => 0,
        })
        .sum();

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
