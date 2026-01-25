use std::{
    collections::HashMap,
    path::PathBuf,
    str::FromStr,
    time::Instant,
};

use crate::{Res, read_input};

type State = Vec<u64>;

#[derive(Debug)]
pub struct Machine {
    lights: u64,
    buttons: State,
    joltage: State,
}

fn button_press(button: &[u64]) -> u64 {
    let mut press = 0;
    for &i in button {
        press |= 1 << i;
    }
    press
}

fn split_delim<T>(s: &str, delims: &[char]) -> Vec<T>
where
    T: FromStr,
{
    s.split(delims)
        .filter_map(|s| s.parse::<T>().ok())
        .collect()
}

impl FromStr for Machine {
    type Err = std::num::ParseIntError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = line.split(" ").collect();
        let n = parts.len();

        let mut lights = 0u64;
        let indicators = parts[0]
            .trim_start_matches('[')
            .trim_end_matches(']')
            .chars();
        for (i, c) in indicators.enumerate() {
            if c == '#' {
                lights |= 1 << i;
            }
        }

        let mut buttons = Vec::with_capacity(n - 2);
        (0..(n - 2)).for_each(|i| {
            let part = parts[i + 1];
            let vals: Vec<u64> = split_delim(part, &[',', '(', ')']);

            buttons.push(button_press(&vals));
        });

        let joltage = split_delim(parts[n - 1], &[',', '{', '}']);

        Ok(Machine {
            lights,
            buttons,
            joltage,
        })
    }
}

fn min_presses_for_lights(buttons: &[u64], target: &u64) -> i32 {
    let n = buttons.len();
    let mut least = i32::MAX;

    for combo in 0..(1u64 << n) {
        let mut bits = 0;
        let mut presses = 0;

        (0..n).for_each(|i| {
            if (combo >> i) & 1 == 1 {
                bits ^= buttons[i];
                presses += 1;
            }
        });

        if bits == *target {
            least = least.min(presses);
        }
    }

    least
}

pub fn puzzle_one(path: &PathBuf) -> Res<i32> {
    let machines: Vec<Machine> = read_input(path, |s| s.parse().unwrap())?;
    let start = Instant::now();
    let mut count: i32 = 0;

    for machine in machines {
        count += min_presses_for_lights(&machine.buttons, &machine.lights);
    }

    let duration = start.elapsed();
    println!("puzzle_one took: {duration:?}");
    Ok(count)
}

fn button_to_idx(buttons: &[u64], num_joltage: usize) -> Vec<State> {
    buttons
        .iter()
        .map(|&b| {
            (0..num_joltage)
                .map(|i| if (b >> i) & 1 != 0 { 1u64 } else { 0u64 })
                .collect::<Vec<u64>>()
        })
        .collect()
}

fn parity_patterns(effects_idx: &[Vec<u64>]) -> HashMap<Vec<u64>, HashMap<Vec<u64>, u64>> {
    use itertools::Itertools;

    let num_buttons = effects_idx.len();
    let num_vars = effects_idx[0].len();
    let mut out: HashMap<Vec<u64>, HashMap<Vec<u64>, u64>> = HashMap::new();

    let ranges: Vec<std::ops::Range<u64>> = (0..num_vars).map(|_| 0..2).collect();
    for pattern in ranges.into_iter().multi_cartesian_product() {
        out.insert(pattern, HashMap::new());
    }

    for num_pressed in 0..=num_buttons {
        for buttons in (0..num_buttons).combinations(num_pressed) {
            let mut pattern = vec![0u64; num_vars];
            for &b in &buttons {
                (0..num_vars).for_each(|i| {
                    pattern[i] += effects_idx[b][i];
                });
            }
            let parity_pattern: Vec<u64> = pattern.iter().map(|x| x % 2).collect();
            let entry = out.get_mut(&parity_pattern).unwrap();
            entry.entry(pattern.clone()).or_insert(num_pressed as u64);
        }
    }

    out
}

fn solve_single(effected_idx: &[Vec<u64>], goal: &Vec<u64>) -> u64 {
    let pattern_costs = parity_patterns(effected_idx);

    fn aux(
        goal: &Vec<u64>,
        pattern_costs: &HashMap<Vec<u64>, HashMap<Vec<u64>, u64>>,
        cache: &mut HashMap<Vec<u64>, u64>,
    ) -> u64 {
        if goal.iter().all(|&x| x == 0) {
            return 0;
        }
        if let Some(&v) = cache.get(goal) {
            return v;
        }

        let parity_goal: Vec<u64> = goal.iter().map(|x| x % 2).collect();
        let mut answer = u64::MAX;

        if let Some(patterns) = pattern_costs.get(&parity_goal) {
            for (pattern, &pattern_cost) in patterns.iter() {
                if goal.iter().zip(pattern.iter()).all(|(&g, &p)| p <= g) {
                    let new_goal: Vec<u64> = goal
                        .iter()
                        .zip(pattern.iter())
                        .map(|(&g, &p)| (g - p) / 2)
                        .collect();
                    let sub = aux(&new_goal, pattern_costs, cache);
                    if sub != u64::MAX {
                        let total = pattern_cost.saturating_add(2 * sub);
                        answer = answer.min(total);
                    }
                }
            }
        }

        cache.insert(goal.clone(), answer);
        answer
    }

    let mut cache = HashMap::new();
    aux(goal, &pattern_costs, &mut cache)
}

pub fn puzzle_two(path: &PathBuf) -> Res<u64> {
    let machines: Vec<Machine> = read_input(path, |s| s.parse().unwrap())?;
    let start = Instant::now();
    let mut count: u64 = 0;

    for machine in machines {
        let effected = button_to_idx(&machine.buttons, machine.joltage.len());
        count += solve_single(&effected, &machine.joltage);
    }

    let duration = start.elapsed();
    println!("puzzle_two took: {duration:?}");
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
