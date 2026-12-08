use core::str;
use std::io;
use std::io::Read;
use timer;

fn step1(lines: Vec<&str>) -> String {
    if lines.len() != 3 {
        return "".to_string();
    }

    let (_, seed) = lines[0].split_once("Seed: ").unwrap();
    let (_, start) = lines[1].split_once("start: ").unwrap();
    let (_, length) = lines[2].split_once("length: ").unwrap();

    let mut seed = seed.to_string();
    let start: usize = start.parse().unwrap();
    let length: usize = length.parse().unwrap();
    let mut n = 1;

    while seed.len() < start + length {
        let idx = n - 1;
        let add: String = seed[idx..idx + n].chars().rev().collect();
        seed.push_str(&add);

        n += 1;
    }

    seed[start - 1..start - 1 + length].to_string()
}

fn compute_len(len: u64, goal: u64) -> (u64, u64) {
    let mut n = 1;
    let mut _len = len;
    while _len + n < goal {
        _len += n;
        n += 1;
    }

    (n, _len)
}

fn step2(lines: Vec<&str>) -> String {
    if lines.len() != 3 {
        return "".to_string();
    }

    let (_, seed) = lines[0].split_once("Seed: ").unwrap();
    let (_, start) = lines[1].split_once("start: ").unwrap();
    let (_, length) = lines[2].split_once("length: ").unwrap();

    let mut seed = seed.to_string();
    let start: u64 = start.parse::<u64>().unwrap() + 100_000_000_000_000;
    let length: u64 = length.parse().unwrap();
    let initial_len = seed.len() as u64;

    let (max_step, _) = compute_len(initial_len, start + length - 1);

    let mut n = 1;
    while seed.len() <= (max_step * 2) as usize {
        let idx = n - 1;
        let add: String = seed[idx..idx + n].chars().rev().collect();
        seed.push_str(&add);

        n += 1;
    }

    let mut result = String::with_capacity(length as usize);
    let chars: Vec<char> = seed.chars().collect();
    for pos in start..start + length {
        if pos <= initial_len {
            result.push(chars[(pos - 1) as usize] as char);
        } else {
            let (n, prev_len) = compute_len(initial_len, pos);
            let idx_in_step = pos - prev_len - 1;
            let source_idx = (2 * n - 2 - idx_in_step) as usize;
            result.push(chars[source_idx] as char);
        }
    }

    result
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
        let input = "Seed: abcde
Password start: 60
Password length: 8
";
        let result = step1(input.lines().collect());
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn step_2_example() {
        let input = "Seed: abcde
Password start: 60
Password length: 8
";
        let result = step2(input.lines().collect());
        assert_eq!(result, "edebcaac");
    }
}
