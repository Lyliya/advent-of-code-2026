use core::str;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::{format, io, println, vec};
use timer;
use z3::ast::{Bool, Int};
use z3::{Optimize, SatResult};

fn find_coord(lines: Vec<&str>, to_find: &str) -> String {
    let mut points: HashMap<&str, (isize, isize)> = HashMap::new();

    while !points.contains_key(to_find) {
        for line in &lines {
            if line.contains("at") {
                let (char, coord) = line.split_once(" is at ").unwrap();
                let (x, y) = coord.split_once(",").unwrap();

                let (x, y): (isize, isize) = (x.parse().unwrap(), y.parse().unwrap());
                points.insert(char, (x, y));
            }

            if line.contains("from") {
                let (target, rest) = line.split_once(" is ").unwrap();
                let (coords, source) = rest.split_once(" from ").unwrap();
                let (x, y) = coords.split_once(",").unwrap();

                let (x, y): (isize, isize) = (x.parse().unwrap(), y.parse().unwrap());

                if let Some(source_coord) = points.get(source) {
                    points.insert(target, (source_coord.0 + x, source_coord.1 + y));
                }
            }

            if line.contains("between") {
                let (target, anchors) = line.split_once(" is between ").unwrap();
                let (a, b) = anchors.split_once(" and ").unwrap();

                if let Some((ax, ay)) = points.get(a)
                    && let Some((bx, by)) = points.get(b)
                {
                    points.insert(target, ((ax + bx) / 2, (ay + by) / 2));
                }
            }
        }
    }

    println!("Known: {}", points.len());

    let (x, y) = points.get(to_find).unwrap();
    format!("{x},{y}")
}

fn step1(lines: Vec<&str>) -> String {
    find_coord(lines, "SHOVEL")
}

fn step2<'a>(lines: Vec<&'a str>) -> String {
    let mut parsed = Vec::new();
    let mut adj: HashMap<&'a str, Vec<&'a str>> = HashMap::new();

    for line in &lines {
        if line.trim().is_empty() {
            continue;
        }
        let names: Vec<&'a str> = if let Some((t, _)) = line.split_once(" is at ") {
            vec![t]
        } else if let Some((t, rest)) = line.split_once(" is between ") {
            let (a, b) = rest.split_once(" and ").unwrap();
            vec![t, a, b]
        } else if let Some((t, rest)) = line.split_once(" is ") {
            let (_, s) = rest.split_once(" from ").unwrap();
            vec![t, s]
        } else {
            continue;
        };

        for &u in &names {
            for &v in &names {
                if u != v {
                    adj.entry(u).or_default().push(v);
                }
            }
        }
        parsed.push((*line, names[0]));
    }

    let mut visited = HashSet::new();
    let mut q = VecDeque::from(["X"]);
    while let Some(curr) = q.pop_front() {
        if visited.insert(curr) {
            if let Some(ns) = adj.get(curr) {
                for &n in ns {
                    if !visited.contains(n) {
                        q.push_back(n);
                    }
                }
            }
        }
    }

    let opt = Optimize::new();
    let mut vars: HashMap<&'a str, (Int, Int)> = HashMap::new();

    let mut get_var = |name: &'a str| -> (Int, Int) {
        vars.entry(name)
            .or_insert_with(|| {
                (
                    Int::new_const(format!("{name}_x")),
                    Int::new_const(format!("{name}_y")),
                )
            })
            .clone()
    };

    for (line, target) in parsed {
        if !visited.contains(target) {
            continue;
        }

        let rule: Bool = if let Some((target, coords)) = line.split_once(" is at ") {
            let (x, y) = coords.split_once(',').unwrap();
            let (x, y): (i64, i64) = (x.parse().unwrap(), y.parse().unwrap());
            let (tx, ty) = get_var(target);
            Bool::and(&[&tx.eq(Int::from_i64(x)), &ty.eq(Int::from_i64(y))])
        } else if let Some((target, rest)) = line.split_once(" is between ") {
            let (a, b) = rest.split_once(" and ").unwrap();
            let (tx, ty) = get_var(target);
            let (ax, ay) = get_var(a);
            let (bx, by) = get_var(b);
            let two = Int::from_i64(2);
            Bool::and(&[&(&tx * &two).eq(&ax + &bx), &(&ty * &two).eq(&ay + &by)])
        } else {
            let (target, rest) = line.split_once(" is ").unwrap();
            let (coords, source) = rest.split_once(" from ").unwrap();
            let (dx, dy) = coords.split_once(',').unwrap();
            let (dx, dy): (i64, i64) = (dx.parse().unwrap(), dy.parse().unwrap());
            let (tx, ty) = get_var(target);
            let (sx, sy) = get_var(source);
            Bool::and(&[
                &tx.eq(&sx + Int::from_i64(dx)),
                &ty.eq(&sy + Int::from_i64(dy)),
            ])
        };

        opt.assert_soft(&rule, 1u32, None);
    }

    assert_eq!(opt.check(&[]), SatResult::Sat, "No solution found!");
    let model = opt.get_model().unwrap();

    let (xx, xy) = &vars["X"];
    let ans_x = model.eval(xx, true).unwrap().as_i64().unwrap();
    let ans_y = model.eval(xy, true).unwrap().as_i64().unwrap();

    format!("{ans_x},{ans_y}")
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
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        let result = step1(input.lines().collect());
        assert_eq!(result, "10185,13797");
    }
}
