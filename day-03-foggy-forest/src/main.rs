use core::str;
use std::io::Read;
use std::{io, println};
use timer;

fn step1(lines: Vec<&str>) -> usize {
    let mut answer = 0;
    let grid: Vec<Vec<char>> = lines
        .into_iter()
        .map(|f| f.trim().chars().collect())
        .collect();
    let max_x = grid[0].len();
    let max_y = grid.len() - 1;

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == '#' {
                for i in 1..max_x - x {
                    if x + i > max_x || y + i > max_y {
                        break;
                    }
                    if grid[y + i][x] == '#' && grid[y][x + i] == '#' && grid[y + i][x + i] == '#' {
                        answer += 1;
                    }
                }
            }
        }
    }

    answer
}

fn step2(lines: Vec<&str>) -> usize {
    let mut answer = 0;
    let grid: Vec<Vec<char>> = lines
        .into_iter()
        .map(|f| f.trim().chars().collect())
        .collect();
    let max_x = grid[0].len() as isize;
    let max_y = grid.len() as isize;

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            let y = y as isize;
            let x = x as isize;

            if cell == '#' {
                for i in y..max_y {
                    for j in x + 1..max_x {
                        if grid[i as usize][j as usize] == '#' {
                            let dist_y = i - y;
                            let dist_x = j - x;

                            let (x3, y3) = (x - dist_y, y + dist_x);
                            let (x4, y4) = (x + dist_x - dist_y, y + dist_y + dist_x);

                            let in_bounds = |cx: isize, cy: isize| {
                                cx >= 0 && cx < max_x && cy >= 0 && cy < max_y
                            };

                            if in_bounds(x3, y3)
                                && in_bounds(x4, y4)
                                && grid[y3 as usize][x3 as usize] == '#'
                                && grid[y4 as usize][x4 as usize] == '#'
                            {
                                answer += 1;
                            }
                        }
                    }
                }
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step1_one_large() {
        let input = "#...#
.....
.....
.....
#...#";
        let result = step1(input.lines().collect());
        assert_eq!(result, 1);
    }

    #[test]
    fn step1_one_medium() {
        let input = ".#..#
.....
.....
.#..#
.....";
        let result = step1(input.lines().collect());
        assert_eq!(result, 1);
    }

    #[test]
    fn step1_one_noise() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 1);
    }

    #[test]
    fn step1_two_large() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 2);
    }

    #[test]
    fn step1_two_noise() {
        let input = ".##..
.##.#
.....
#.##.
..##.
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 2);
    }

    #[test]
    fn step1_thirty() {
        let input = "#####
#####
#####
#####
#####
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 30);
    }
}
