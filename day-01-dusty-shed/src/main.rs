use core::str;
use std::io::Read;
use std::{io, println, vec};
use timer;

fn step1(lines: Vec<&str>) -> u32 {
    let mut vec: Vec<(String, u32)> = vec![];
    let mut answer: u32 = 1;

    for line in lines {
        if let Some((_, count)) = vec.iter_mut().find(|(key, _)| key == line) {
            *count += 1;
        } else {
            vec.push((line.to_string(), 1));
        }
    }

    vec.sort_by(|(_, a), (_, b)| b.cmp(a));

    for (l, _) in &vec[0..3] {
        answer *= l.parse::<u32>().unwrap();
    }

    answer
}

fn step2(lines: Vec<&str>) -> u32 {
    let mut vec: Vec<(String, u32)> = vec![];
    let mut answer: u32 = 1;

    for line in lines {
        if let Some((_, count)) = vec.iter_mut().find(|(key, _)| key == line) {
            *count += 1;
        } else {
            vec.push((line.to_string(), 1));
        }
    }

    vec.sort_by(|(_, a), (_, b)| a.cmp(b));

    for (l, _) in &vec[0..3] {
        answer *= l.parse::<u32>().unwrap();
    }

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
