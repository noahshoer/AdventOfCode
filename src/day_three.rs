use std::path::PathBuf;

use crate::{Res, read_input};

pub fn puzzle_one(path: &PathBuf) -> Res<usize> {
    let values = read_input(path, |s| s)?;
    let mut count: usize = 0;

    for bank in values {
        count += largest_n_joltage(&bank, 2);
    }

    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<usize> {
    let values = read_input(path, |s| s)?;
    let mut count: usize = 0;

    for bank in values {
        count += largest_n_joltage(&bank, 12);
    }

    Ok(count)
}

#[allow(clippy::needless_range_loop)]
#[allow(clippy::mut_range_bound)]
pub fn largest_n_joltage(bank: &str, n: usize) -> usize {
    let bank_bytes = bank.as_bytes();
    let len = bank_bytes.len();
    let mut slice: Vec<u8> = vec![b'0'; n];
    let mut start = 0;
    for i in 0..n {
        for j in start..(len - (n - i) + 1) {
            let test = bank_bytes[j];
            if test > slice[i] {
                slice[i] = test;
                start = j + 1;
            }
            if test == b'9' {
                break;
            }
        }
    }
    String::from_utf8(slice).unwrap().parse::<usize>().unwrap()
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure() {
        let s = "234234234234278";
        assert_eq!(largest_n_joltage(s, 2), 78);
        let s = "2233643232222242333443433223122333324326451323323334325223136631334332233233323164354342233332238233";
        assert_eq!(largest_n_joltage(s, 2), 83);
        let s = "987654321111111";
        assert_eq!(largest_n_joltage(s, 2), 98);
        let s = "811111111111119";
        assert_eq!(largest_n_joltage(s, 2), 89);
        let s = "818181911112111";
        assert_eq!(largest_n_joltage(s, 2), 92);

        let s = "4322212422212222222222112222221252322222222222121152214312222222226122122421262632221222352222223522";
        assert_eq!(largest_n_joltage(s, 2), 66);

        let bank = "2921833253133742442324622132642228232344243922221222431224543231122332332233333123362234243552323522";
        assert_eq!(largest_n_joltage(bank, 2), 99);
    }
}
