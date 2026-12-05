use core::str;
use std::collections::HashSet;
use std::io;
use std::io::Read;
use timer;

fn apply_button_with_limit(output: usize, button: &str, limit: usize) -> usize {
    if button.contains("*") {
        let mult: usize = button[1..].parse().unwrap();
        let tmp = output * mult;
        if tmp.to_string().len() <= limit {
            return tmp;
        }
        output
    } else if button.contains("/") {
        let div: usize = button[1..].parse().unwrap();
        output / div
    } else if button.contains("->") {
        let (a, b) = button.split_once("->").unwrap();
        let tmp = output.to_string().replace(a, b);
        tmp.parse().unwrap_or(output)
    } else {
        match button {
            "oct" => {
                let oct = format!("{:o}", output);
                if oct.len() <= limit {
                    oct.parse().unwrap()
                } else {
                    output
                }
            }
            "bksp" => output / 10,
            _ => {
                let mut tmp = output.to_string();
                if tmp.len() <= limit {
                    tmp.push_str(button);
                    tmp.parse().unwrap()
                } else {
                    output
                }
            }
        }
    }
}

fn dfs(
    ops: &[&str],
    output: usize,
    depth: usize,
    visited: &mut HashSet<(usize, usize)>,
    results: &mut HashSet<usize>,
) {
    if depth > 3 {
        return;
    }

    if !visited.insert((output, depth)) {
        return;
    }

    if output != 0 {
        results.insert(output);
    }

    for &op in ops {
        let next = apply_button_with_limit(output, op, 9999999);
        dfs(ops, next, depth + 1, visited, results);
    }
}

fn step1(lines: Vec<&str>) -> usize {
    if lines.len() == 0 {
        return 0;
    }

    let cleaned_ops = lines[0].replace("[", "").replace("]", "");
    let ops: Vec<&str> = cleaned_ops.split_whitespace().collect();

    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut results: HashSet<usize> = HashSet::new();

    dfs(&ops, 0, 0, &mut visited, &mut results);

    results.iter().sum()
}

fn dfs_with_limit(
    ops: &[&str],
    output: usize,
    limit: usize,
    visited: &mut HashSet<usize>,
    results: &mut HashSet<usize>,
) {
    if output.to_string().len() > limit {
        return;
    }

    if !visited.insert(output) {
        return;
    }

    if output != 0 {
        results.insert(output);
    }

    for &op in ops {
        let next = apply_button_with_limit(output, op, limit);
        dfs_with_limit(ops, next, limit, visited, results);
    }
}

fn step2(lines: Vec<&str>) -> usize {
    if lines.len() == 0 {
        return 0;
    }

    let cleaned_ops = lines[0].replace("[", "").replace("]", "");
    let ops: Vec<&str> = cleaned_ops.split_whitespace().collect();

    let mut visited: HashSet<usize> = HashSet::new();
    let mut results: HashSet<usize> = HashSet::new();

    dfs_with_limit(&ops, 0, 4, &mut visited, &mut results);

    results.iter().sum()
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
    fn step_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = step1(input.lines().collect());
        assert_eq!(result, 4268);
    }

    #[test]
    fn step_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = step2(input.lines().collect());
        assert_eq!(result, 35332647);
    }
}

// 37933554
