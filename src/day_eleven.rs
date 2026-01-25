use std::{collections::HashMap, fs, path::PathBuf, time::Instant};

use crate::Res;

struct Graph<'a> {
    adj: HashMap<&'a str, Vec<&'a str>>,
}

impl<'a> Graph<'a> {
    fn get(&self, id: &str) -> &Vec<&'a str> {
        self.adj.get(id).unwrap()
    }
}

fn build_graph<'a>(graph: &mut Graph<'a>, input: &'a str) {
    for line in input.lines() {
        add_node_from_line(graph, line);
    }
}

fn add_node_from_line<'a>(graph: &mut Graph<'a>, line: &'a str) {
    let mut ids = line.split_whitespace();

    let src = ids.next().unwrap().trim_end_matches(":");
    let dests = ids.collect();
    graph.adj.insert(src, dests);
}

pub fn puzzle_one(path: &PathBuf) -> Res<i64> {
    let mut graph: Graph = Graph {
        adj: HashMap::new(),
    };

    let input: String = fs::read_to_string(path)?;
    build_graph(&mut graph, &input);
    let start = Instant::now();

    let start_id = "you";
    let mut count = 0;
    let mut to_vist: Vec<&str> = Vec::new();
    to_vist.push(start_id);
    while let Some(curr_id) = to_vist.pop() {
        if curr_id == "out" {
            count += 1;
            continue;
        }

        let dests_iter = graph.get(curr_id).iter();
        for dest in dests_iter {
            to_vist.push(*dest);
        }
    }

    let duration = start.elapsed();
    println!("puzzle_one took: {duration:?}");
    Ok(count)
}

pub fn puzzle_two(path: &PathBuf) -> Res<i64> {
    let mut graph: Graph = Graph {
        adj: HashMap::new(),
    };

    let input: String = fs::read_to_string(path)?;
    build_graph(&mut graph, &input);
    let start = Instant::now();

    let mut visited: HashMap<(&str, bool, bool), i64> = HashMap::new();

    fn dfs<'a>(
        id: &'a str,
        dac: bool,
        fft: bool,
        graph: &Graph<'a>,
        visited: &mut HashMap<(&'a str, bool, bool), i64>,
    ) -> i64 {
        if id == "out" {
            return if dac && fft { 1 } else { 0 };
        }

        let key = (id, dac, fft);
        if let Some(&count) = visited.get(&key) {
            return count;
        }

        let mut count = 0;

        for &child_id in graph.get(id) {
            let new_dac = id == "dac" || dac;
            let new_fft = id == "fft" || fft;
            count += dfs(child_id, new_dac, new_fft, graph, visited);
        }

        visited.insert(key, count);
        count
    }

    let count = dfs("svr", false, false, &graph, &mut visited);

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
