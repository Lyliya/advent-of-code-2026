use core::str;
use std::collections::{HashMap, HashSet};
use std::io;
use std::io::Read;
use timer;

fn find_next<'a>(
    graph: &'a HashMap<&'a str, HashSet<&'a str>>,
    from: &'a str,
    visited: &mut HashSet<&'a str>,
) -> &'a str {
    let node = graph.get(from).unwrap();
    let mut count: HashMap<&str, usize> = HashMap::new();
    visited.extend([from]);

    for path in node {
        if !visited.contains(path) {
            let new_node = graph.get(path).unwrap();

            for connection in new_node {
                if !visited.contains(*connection) {
                    count.entry(connection).and_modify(|n| *n += 1).or_insert(1);
                }
            }
        }
    }

    visited.extend(node);

    let r = count.into_iter().max_by_key(|&(_, count)| count).unwrap().0;

    r
}

fn find_path<'a>(graph: &'a HashMap<&'a str, HashSet<&'a str>>, from: &'a str) -> Vec<&'a str> {
    let mut current = from;
    let mut path: Vec<&'a str> = vec![];
    let mut visited: HashSet<&'a str> = HashSet::from([from]);

    loop {
        let next = find_next(graph, current, &mut visited);
        current = next;
        path.push(next);

        if graph.get(next).unwrap().len() == 2 {
            break;
        }
    }

    path
}

fn find_common<'a>(lists: &[Vec<&'a str>]) -> &'a str {
    let mut count: HashMap<&str, usize> = HashMap::new();

    for list in lists {
        for el in list {
            count.entry(el).and_modify(|n| *n += 1).or_insert(1);
        }
    }

    count.into_iter().max_by_key(|&(_, count)| count).unwrap().0
}

fn step1(lines: Vec<&str>) -> usize {
    let mut graph: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in lines {
        let (start, connections_str) = line.split_once("-").unwrap();
        let connections: Vec<&str> = connections_str.split(",").collect();

        graph
            .entry(start)
            .or_default()
            .extend(connections.iter().copied());

        for node in &connections {
            graph.entry(node).or_default().extend([start]);
        }
    }

    let mut edges: Vec<&str> = vec![];

    for (key, value) in &graph {
        if value.len() == 2 {
            edges.push(key);
        }
    }

    let mut paths: Vec<_> = vec![];
    for edge in edges {
        paths.push(find_path(&graph, edge));
    }

    find_common(&paths).parse().unwrap()
}

fn step2(lines: Vec<&str>) -> usize {
    let mut answer = 0;

    answer
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");
    let lines: Vec<&str> = input.lines().collect();

    let (step1_answer, step1_time) = timer::measure(|| step1(lines.clone()));
    let (step2_answer, step2_time) = timer::measure(|| step2(lines.clone()));

    println!("Step 1 answer: {}, in {:?}", step1_answer, step1_time);
    println!("Step 2 answer: {}, in {:?}", step2_answer, step2_time);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

    #[test]
    fn step_1_example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let result = step1(input.lines().collect());
        assert_eq!(result, 6);
    }

    #[test]
    fn step_1_example_diag() {
        let input = "21-22,13
22-23,14
23-24,15
24-25,16
25-20
13-14,7
14-15,8
15-9,16
16-20,12
20-19
7-8,3
8-4,9
9-6,12
12-11,19
19-18
3-4,1
4-6,2
6-5,11
11-18,10
18-17
1-2
2-5
5-10
10-17";
        let result = step1(input.lines().collect());
        assert_eq!(result, 9);
    }
}
