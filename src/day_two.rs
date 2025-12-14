use std::error::Error;

use crate::{Res, read_input};
use std::path::PathBuf;

pub fn extract_ids(path: &PathBuf) -> Res<Vec<String>> {
    let input: String = read_input(path, |s| s)?.pop().expect("expected on element");
    let ranges = input.split(',').map(|s| s.to_string()).collect();
    Ok(ranges)
}

pub fn puzzle_one(path: &PathBuf) -> Result<i64, Box<dyn Error>> {
    let ranges = extract_ids(path)?;
    let mut count: i64 = 0;

    for range in ranges {
        let (start, end) = range.split_once("-").ok_or("invalid range")?;
        let start: i64 = start.parse()?;
        let end: i64 = end.parse()?;

        for num in start..=end {
            let numstr = num.to_string();
            if numstr.len() % 2 != 0 {
                continue;
            }

            let (first, second) = numstr.split_at(numstr.len() / 2);
            if first == second {
                count += num;
            }
        }
    }

    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let ranges = extract_ids(path)?;

    let mut count: i64 = 0;
    for range in ranges {
        let (start, end) = range.split_once("-").ok_or("invalid range")?;
        let start: i64 = start.parse()?;
        let end: i64 = end.parse()?;

        for num in start..=end {
            let numstr = num.to_string();
            if let Some(len) = repeat_length(&numstr) {
                if len != numstr.len() {
                    count += num;
                }
            }
        }
    }

    Ok(count)
}

pub fn failure_table(pat: &str) -> Vec<usize> {
    let chars: Vec<char> = pat.chars().collect();
    let m = chars.len();
    let mut table = vec![0; m];
    let mut i = 0;
    table[0] = 0;

    for j in 1..m {
        while i > 0 && chars[i] != chars[j] {
            i = table[i - 1];
        }
        if chars[i] == chars[j] {
            i += 1;
        }
        table[j] = i;
    }

    table
}

pub fn repeat_length(pat: &str) -> Option<usize> {
    let ft = failure_table(pat);

    let len = pat.len();
    let repeat_len = len - ft.last().unwrap();

    if len % repeat_len == 0 {
        return Some(repeat_len);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure() {
        let s = "ababab";
        let exp = vec![0, 0, 1, 2, 3, 4];
        assert_eq!(failure_table(s), exp);
    }

    #[test]
    fn repeats() {
        let s = "1111111";
        assert_eq!(repeat_length(s), Some(1));
    }

    #[test]
    fn no_repeats() {
        let s = "1234567";
        assert_eq!(repeat_length(s), None);
    }

    #[test]
    fn repeat_at_end() {
        let s = "12345656";
        assert_eq!(repeat_length(s), Some(8));
    }

    #[test]
    fn return_none() {
        let s = "1061121";
        assert_eq!(repeat_length(s), None);
    }
}
