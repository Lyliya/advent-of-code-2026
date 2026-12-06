use core::str;
use std::collections::{HashMap, HashSet, VecDeque};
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

    let edges = graph.iter().filter(|(_, v)| v.len() == 2).map(&|(k, _)| k);
    let paths: Vec<Vec<&str>> = edges.map(|e| find_path(&graph, e)).collect();

    find_common(&paths).parse().unwrap()
}

fn bfs<'a>(
    graph: &'a HashMap<&'a str, HashSet<&'a str>>,
    start: &'a str,
    end: &'a str,
) -> Option<usize> {
    if start == end {
        return Some(0);
    }

    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        let d = dist[curr];
        if let Some(neighbors) = graph.get(curr) {
            for &next in neighbors {
                if !dist.contains_key(next) {
                    let next_dist = d + 1;
                    if next == end {
                        return Some(next_dist);
                    }
                    dist.insert(next, next_dist);
                    queue.push_back(next);
                }
            }
        }
    }

    None
}

fn compute_all_possible_position(point: (isize, isize), dist: usize) -> Vec<(isize, isize)> {
    let d: isize = dist as isize;
    let mut positions = Vec::new();
    for dx in -d..=d {
        let rem = d - dx.abs();
        if rem == 0 {
            positions.push((point.0 + dx, point.1));
        } else {
            positions.push((point.0 + dx, point.1 - rem));
            positions.push((point.0 + dx, point.1 + rem));
        }
    }
    positions
}

fn find_common_position(lists: &[Vec<(isize, isize)>]) -> Vec<(isize, isize)> {
    let mut count: HashMap<(isize, isize), usize> = HashMap::new();

    for list in lists {
        for el in list {
            count.entry(*el).and_modify(|n| *n += 1).or_insert(1);
        }
    }

    let &max_count = count.values().max().unwrap();

    count
        .into_iter()
        .filter(|&(_, c)| c == max_count)
        .map(|(pos, _)| pos)
        .collect::<Vec<(isize, isize)>>()
}

fn manhattan_distance(a: (isize, isize), b: (isize, isize)) -> isize {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn narrow(
    current_candidates: &[(isize, isize)],
    reference_positions: &[(isize, isize)],
    dist: usize,
) -> Vec<(isize, isize)> {
    let target_dist = dist as isize;

    current_candidates
        .iter()
        .copied()
        .filter(|&pos| {
            reference_positions
                .iter()
                .any(|&ref_pos| manhattan_distance(pos, ref_pos) == target_dist)
        })
        .collect()
}

fn find_possible_position(graph: &HashMap<&str, HashSet<&str>>, node: &str) -> Vec<(isize, isize)> {
    let point_1 = (47, 30);
    let point_2 = (29, 59);
    let point_3 = (56, 35);

    let d1: usize = bfs(&graph, "1", node).unwrap();
    let d2 = bfs(&graph, "2", node).unwrap();
    let d3 = bfs(&graph, "3", node).unwrap();

    let pos = vec![
        compute_all_possible_position(point_1, d1),
        compute_all_possible_position(point_2, d2),
        compute_all_possible_position(point_3, d3),
    ];

    find_common_position(&pos)
}

fn step2(lines: Vec<&str>) -> String {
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

    let edges = graph.iter().filter(|(_, v)| v.len() == 2).map(&|(k, _)| k);

    let search = "2026";

    let mut possible_positions = find_possible_position(&graph, search);

    for edge in edges {
        let r = narrow(
            &possible_positions,
            &find_possible_position(&graph, edge),
            bfs(&graph, edge, search).unwrap(),
        );

        match r.len() {
            0 => return "No match".to_string(),
            1 => return format!("{},{}", r[0].0, r[0].1),
            _ => possible_positions = r,
        }
    }

    "No position".to_string()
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

// Narrow: [(33, 41), (29, 37), (42, 50), (45, 53), (43, 51), (41, 49), (47, 55), (32, 40), (44, 52), (30, 38), (46, 54), (31, 39)]
