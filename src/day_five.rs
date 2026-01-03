use std::{path::PathBuf};

use crate::{Res, read_input};

pub fn get_fresh_ids(ranges: &[String]) -> Res<Vec<(i64, i64)>> {
    let mut ids: Vec<(i64, i64)> = Vec::new();

    for range in ranges {
        let (start, end) = range.split_once("-").unwrap();

        let start: i64 = start.parse()?;
        let end: i64 = end.parse()?;

        ids.push((start, end));

    }

    ids.sort_by_key(|i| i.0);

    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ids.len());
    let mut cur = ids[0];
    for (start, end) in ids.into_iter().skip(1) {
        if start <= cur.1 {
            if end > cur.1 {
                cur.1 = end;
            }
        } else {
            merged.push(cur);
            cur = (start, end);
        }
    }

    merged.push(cur);

    Ok(merged)
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s)?;
    
    let break_idx = values.iter().position(|s| s.is_empty()).unwrap();
    let fresh_ids = get_fresh_ids(&values[0..break_idx])?;

    let mut count = 0;
    for value in &values[(break_idx+1)..] {
        let id: i64 = value.parse()?;

        let mut low = 0;
        let mut high = fresh_ids.len();

        while low < high {
            let mid = (low + high) / 2;
            if fresh_ids[mid].0 > id {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        if low > 0 {
            let (start, end) = fresh_ids[low - 1];
            if id >= start && id <= end {
                count += 1;
            }
        }
    }

    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let values = read_input(path, |s| s)?;
    let mut count = 0;

    let break_idx = values.iter().position(|s| s.is_empty()).unwrap();
    let ranges = get_fresh_ids(&values[0..break_idx])?;
    for (start, end) in ranges {
        count += (end - start) + 1;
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
