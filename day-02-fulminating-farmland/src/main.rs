use core::str;
use std::collections::HashMap;
use std::io;
use std::io::Read;
use timer;

fn compute_distance(chars: Vec<char>) -> usize {
    let mut distance = 1;
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    for char in chars {
        while char != waypoints[distance % waypoints.len()] {
            distance += 1;
        }
        distance += 1;
    }

    distance - 1
}

fn step1(lines: Vec<&str>) -> usize {
    if lines.len() < 1 {
        return 0;
    }

    compute_distance(lines[0].chars().collect::<Vec<char>>())
}

fn step2(lines: Vec<&str>) -> usize {
    if lines.len() < 1 {
        return 0;
    }

    let mut chars = lines[0].chars().collect::<Vec<char>>();
    let map = HashMap::from([('r', 6), ('v', 5), ('b', 4), ('g', 3), ('y', 2), ('o', 1)]);

    chars.sort_by(|a, b| {
        let Some(a_i) = map.get(a) else {
            return std::cmp::Ordering::Equal;
        };
        let Some(b_i) = map.get(b) else {
            return std::cmp::Ordering::Equal;
        };

        b_i.cmp(a_i)
    });

    compute_distance(chars)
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
