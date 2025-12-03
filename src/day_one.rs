use std::error::Error;

use crate::read_input;
use std::path::PathBuf;

pub fn puzzle_one(path: &PathBuf) -> Result<i32, Box<dyn Error>> {
    let turns = read_input(path)?;
    let mut count = 0;
    let mut pos = 50;

    for turn in turns {
        let (dir, num) = turn.split_at(1);
        let direction = dir.as_bytes()[0] as char;
        let times: i32 = num.parse()?;

        pos = new_pos(direction, pos, times)?;

        if pos == 0 {
            count += 1;
        }
    }

    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Result<i32, Box<dyn Error>> {
    let turns = read_input(path)?;
    let mut count = 0;
    let mut pos = 50;

    for turn in turns {
        let (dir, num) = turn.split_at(1);
        let direction = dir.as_bytes()[0] as char;
        let times: i32 = num.parse()?;

        count += revs(direction, pos, times)?;
        pos = new_pos(direction, pos, times)?;
    }

    Ok(count)
}

pub fn new_pos(d: char, pos: i32, times: i32) -> Result<i32, Box<dyn Error>> {
    let new_pos = match d {
        'L' => pos - times,
        'R' => pos + times,
        d => return Err(format!("Invalid direction: {d}").into()),
    }
    .rem_euclid(100);
    Ok(new_pos)
}

pub fn revs(d: char, pos: i32, times: i32) -> Result<i32, Box<dyn Error>> {
    let count = match d {
        'L' => {
            if times < pos {
                0
            } else {
                let offset = match pos {
                    0 => 0,
                    _ => 1
                };
                (times - pos) / 100 + offset
            }
        }
        'R' => {
            (pos + times) / 100
        }
        d => return Err(format!("Invalid direction: {d}").into()),
    };

    Ok(count)
}