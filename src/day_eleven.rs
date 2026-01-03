use std::path::PathBuf;

use crate::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s)?;
    let mut count: i64 = 0;

    for _value in values {
        count += 1
    }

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
