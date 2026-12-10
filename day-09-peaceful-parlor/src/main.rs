use core::str;
use std::io::Read;
use std::{io, println};
use timer;

// fn display_grid(grid: &[Vec<char>]) {
//     for line in grid {
//         let s: String = line.iter().collect();
//         println!("{}", s);
//     }
// }

fn get_obstructions(grid: &[Vec<char>], (x, y): (usize, usize)) -> (bool, bool, bool, bool) {
    let top: bool = if y > 0 {
        match grid[y - 1][x] {
            '#' | '-' | 'L' | 'J' => true,
            _ => false,
        }
    } else {
        true
    };
    let bottom: bool = if y < grid.len() - 1 {
        match grid[y + 1][x] {
            '#' | 'F' | '7' | '-' => true,
            _ => false,
        }
    } else {
        true
    };
    let left: bool = if x > 0 {
        match grid[y][x - 1] {
            '#' | '7' | 'J' | '|' => true,
            _ => false,
        }
    } else {
        true
    };
    let right: bool = if x < grid[y].len() - 1 {
        match grid[y][x + 1] {
            '#' | 'L' | 'F' | '|' => true,
            _ => false,
        }
    } else {
        true
    };

    (top, bottom, left, right)
}

fn compute_print_time(grid: &[Vec<char>]) -> usize {
    let mut print_time = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let position_factor = 1 + y + (x * 1000);

            match grid[y][x] {
                '|' => print_time += 2 * position_factor,
                '-' => print_time += 3 * position_factor,
                'F' => print_time += 5 * position_factor,
                '7' => print_time += 7 * position_factor,
                'L' => print_time += 11 * position_factor,
                'J' => print_time += 13 * position_factor,
                _ => {}
            }
        }
    }

    print_time
}

fn get_chars(grid: &[Vec<char>], (x, y): (usize, usize)) -> (char, char, char, char) {
    let tc = if y > 0 && grid[y - 1][x] != '.' {
        grid[y - 1][x]
    } else {
        '#'
    };
    let bc = if y < grid.len() - 1 && grid[y + 1][x] != '.' {
        grid[y + 1][x]
    } else {
        '#'
    };
    let lc = if x > 0 && grid[y][x - 1] != '.' {
        grid[y][x - 1]
    } else {
        '#'
    };
    let rc = if x < grid[y].len() - 1 && grid[y][x + 1] != '.' {
        grid[y][x + 1]
    } else {
        '#'
    };

    (tc, bc, lc, rc)
}

fn step1(lines: Vec<&str>) -> usize {
    let mut grid: Vec<Vec<char>> = lines.into_iter().map(|f| f.chars().collect()).collect();

    loop {
        let mut changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] == '.' {
                    let (top, bottom, left, right) = get_obstructions(&grid, (x, y));
                    match (top, bottom, left, right) {
                        // top & left
                        (true, false, true, false) => {
                            grid[y][x] = 'F';
                            changed = true;
                        }
                        // top & right
                        (true, false, false, true) => {
                            grid[y][x] = '7';
                            changed = true;
                        }
                        // bottom & left
                        (false, true, true, false) => {
                            grid[y][x] = 'L';
                            changed = true;
                        }
                        // bottom & right
                        (false, true, false, true) => {
                            grid[y][x] = 'J';
                            changed = true;
                        }
                        (false, false, true, true) => {
                            grid[y][x] = '|';
                            changed = true;
                        }
                        (true, true, false, false) => {
                            grid[y][x] = '-';
                            changed = true;
                        }
                        _ => {
                            let (tc, bc, lc, rc) = get_chars(&grid, (x, y));
                            if (tc == 'F' || tc == '7' || tc == '|')
                                && (bc == 'L' || bc == 'J' || bc == '|')
                            {
                                grid[y][x] = '|';
                                changed = true;
                            }
                            if (lc == 'F' || lc == 'L' || lc == '-')
                                && (rc == '7' || rc == 'J' || rc == '-')
                            {
                                grid[y][x] = '-';
                                changed = true;
                            }
                            // F, 7, L, J
                            if (bc == '|' || bc == 'J' || bc == 'L')
                                && (rc == '-' || rc == '7' || rc == 'J')
                            {
                                grid[y][x] = 'F';
                                changed = true;
                            }
                            // 7, L, J
                            if (bc == '|' || bc == 'J' || bc == 'L')
                                && (lc == '-' || lc == 'L' || lc == 'F')
                            {
                                grid[y][x] = '7';
                                changed = true;
                            }
                            // L
                            if (tc == '|' || tc == '7' || tc == 'F')
                                && (rc == '-' || rc == '7' || rc == 'J')
                            {
                                grid[y][x] = 'L';
                                changed = true;
                            }
                            // J
                            if (tc == '|' || tc == '7' || tc == 'F')
                                && (lc == '-' || lc == 'L' || lc == 'F')
                            {
                                grid[y][x] = 'J';
                                changed = true;
                            }
                        }
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    compute_print_time(&grid)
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
        let input = "...#..
......
F...F.
L..7..
......
...#..
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 290521);
    }

    #[test]
    fn step_1_big_example() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

        let result = step1(input.lines().collect());
        assert_eq!(result, 1853455);
    }

    #[test]
    fn test_compute_print_time() {
        let input = "F-7
|#|
L-J
";
        let lines: Vec<&str> = input.lines().collect();
        let grid: Vec<Vec<char>> = lines.into_iter().map(|f| f.chars().collect()).collect();
        let result = compute_print_time(&grid);
        assert_eq!(result, 50104);
    }
}
