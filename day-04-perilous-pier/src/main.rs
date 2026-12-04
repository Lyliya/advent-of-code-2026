use std::io;
use std::io::Read;
use timer;

fn check_all_same(line: &str, jump: usize) -> bool {
    let chars: Vec<char> = line.chars().collect();

    for n in 0..jump {
        let mut first_letter: Option<char> = None;
        let mut i = n;

        while i < chars.len() {
            if chars[i] != '?' {
                match first_letter {
                    None => first_letter = Some(chars[i]),
                    Some(c) if c != chars[i] => return false,
                    _ => {}
                }
            }
            i += jump;
        }
    }

    true
}

fn compute_instruction(line: &str) -> usize {
    let len = line.chars().count();
    if len == 0 {
        return 0;
    }

    for i in 1..=len {
        if check_all_same(line, i) {
            return i;
        }
    }

    len
}

fn step1(lines: Vec<&str>) -> usize {
    let mut answer = 0;

    for line in lines {
        answer += compute_instruction(line);
    }

    answer
}

fn step2(lines: Vec<&str>) -> usize {
    let barcode = lines.join("");

    compute_instruction(&barcode)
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
    use std::assert_eq;

    use super::*;

    #[test]
    fn step_1_all_question_mark() {
        let input = "???";
        let result = step1(input.lines().collect());
        assert_eq!(result, 1);
    }

    #[test]
    fn step_1_repeating() {
        let input = "rgbrgbrgbr";
        let result = step1(input.lines().collect());
        assert_eq!(result, 3);
    }

    #[test]
    fn step_1_start_question_mark() {
        let input = "?rv";
        let result = step1(input.lines().collect());
        assert_eq!(result, 2);
    }

    #[test]
    fn step_1_3() {
        let input = "o??v???y";
        let result = step1(input.lines().collect());
        assert_eq!(result, 5);
    }

    #[test]
    fn step_1_4() {
        let input = "??bg?v??";
        let result = step1(input.lines().collect());
        assert_eq!(result, 4);
    }

    #[test]
    fn step_1_one_letter() {
        let input = "??b?????";
        let result = step1(input.lines().collect());
        assert_eq!(result, 1);
    }

    #[test]
    fn step_1_example() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 16);
    }

    #[test]
    fn step_2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
        let result = step2(input.lines().collect());
        assert_eq!(result, 16);
    }
}
