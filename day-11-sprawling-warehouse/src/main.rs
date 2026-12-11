use core::str;
use std::collections::HashMap;
use std::io;
use std::io::Read;
use timer;

fn parse_acc(s: &str, acc: isize) -> isize {
    if s == "acc" {
        acc
    } else {
        s.parse::<isize>().unwrap()
    }
}

// calc is short for calculator
fn calc(eq: &str, acc: isize) -> isize {
    let split: Vec<&str> = eq.split_whitespace().collect();

    if split.len() != 3 {
        return acc;
    }

    let a = parse_acc(split[0], acc);
    let op = split[1];
    let b = parse_acc(split[2], acc);

    match op {
        "-" => return a - b,
        "+" => return a + b,
        _ => return acc,
    }
}

fn check_cond(cond: Option<&str>, acc: isize) -> bool {
    if cond.is_none() {
        return false;
    }

    let split: Vec<&str> = cond.unwrap().split_whitespace().collect();

    if split.len() != 3 {
        return false;
    }

    let a = parse_acc(split[0], acc);
    let op = split[1];
    let b = parse_acc(split[2], acc);

    match op {
        ">" => return a > b,
        "<" => return a < b,
        _ => return false,
    }
}

fn step1(lines: Vec<&str>) -> isize {
    let mut acc = 2026;

    for line in lines {
        if let Some((_, op)) = line.split_once("acc = ") {
            if let Some((eq, cond)) = op.split_once(" if ") {
                if check_cond(Some(cond), acc) {
                    acc = calc(eq, acc);
                }
            } else {
                acc = calc(op, acc);
            }
        }
    }

    acc
}

// calc is short for calculator btw
fn calc_interval(eq: &str, (low, high): (i128, i128)) -> (i128, i128) {
    let split: Vec<&str> = eq.split_whitespace().collect();
    match (split[0], split[1], split[2]) {
        ("acc", "+", b) => {
            let k: i128 = b.parse().unwrap();
            (low + k, high + k)
        }
        (a, "-", "acc") => {
            let k: i128 = a.parse().unwrap();
            (k - high, k - low)
        }
        _ => panic!("{eq}"),
    }
}

fn split_interval(
    cond: &str,
    (low, high): (i128, i128),
) -> (Option<(i128, i128)>, Option<(i128, i128)>) {
    let split: Vec<&str> = cond.split_whitespace().collect();
    let t: i128 = split[2].parse().unwrap();
    let (yes, no) = match split[1] {
        "<" => ((low, high.min(t - 1)), (low.max(t), high)),
        ">" => ((low.max(t + 1), high), (low, high.min(t))),
        _ => panic!("unsupported condition: {cond}"),
    };
    let keep = |(a, b): (i128, i128)| (a <= b).then_some((a, b));
    (keep(yes), keep(no))
}

fn step2(lines: Vec<&str>) -> u128 {
    const INF: i128 = 1 << 100;
    let mut intervals: HashMap<(i128, i128), u128> = HashMap::from([((-INF, INF), 1)]);

    for line in lines {
        let Some((_, op)) = line.split_once("acc = ") else {
            continue;
        };

        let mut next: HashMap<(i128, i128), u128> = HashMap::new();
        for (interval, count) in intervals {
            if let Some((eq, cond)) = op.split_once(" if ") {
                let (yes, no) = split_interval(cond, interval);
                if let Some(interval) = yes {
                    *next.entry(calc_interval(eq, interval)).or_default() += count;
                }
                if let Some(interval) = no {
                    *next.entry(interval).or_default() += count;
                }
            } else {
                *next.entry(calc_interval(op, interval)).or_default() += count;
            }
        }
        intervals = next;
    }

    intervals
        .iter()
        .filter(|((low, hi), _)| *low <= 2026 && 2026 <= *hi)
        .map(|(_, count)| count)
        .sum()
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
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let result = step1(input.lines().collect());
        assert_eq!(result, 3545);
    }

    #[test]
    fn step_2_example() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let result = step2(input.lines().collect());
        assert_eq!(result, 40);
    }
}
