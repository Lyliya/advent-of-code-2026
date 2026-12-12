use core::str;
use std::io::Read;
use std::{io, println};
use timer;

fn tile_dirs(c: char) -> Option<[bool; 4]> {
    match c {
        '|' => Some([true, true, false, false]),
        '-' => Some([false, false, true, true]),
        'F' => Some([false, true, false, true]),
        '7' => Some([false, true, true, false]),
        'L' => Some([true, false, false, true]),
        'J' => Some([true, false, true, false]),
        _ => None,
    }
}

const SHAPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

const OFFSETS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn neighbour(grid: &[Vec<char>], (x, y): (usize, usize), d: usize) -> char {
    let nx = x.checked_add_signed(OFFSETS[d].0);
    let ny = y.checked_add_signed(OFFSETS[d].1);
    match (nx, ny) {
        (Some(nx), Some(ny)) if ny < grid.len() && nx < grid[ny].len() => grid[ny][nx],
        _ => '#',
    }
}

fn fits(grid: &[Vec<char>], pos: (usize, usize), shape: char) -> bool {
    let dirs = tile_dirs(shape).unwrap();
    (0..4).all(|d| {
        let n = neighbour(grid, pos, d);
        if n == '.' {
            return true;
        }
        let n_points_to_us = tile_dirs(n).is_some_and(|nd| nd[d ^ 1]);
        dirs[d] == n_points_to_us
    })
}

fn possible_shapes(grid: &[Vec<char>], pos: (usize, usize)) -> Vec<char> {
    SHAPES.into_iter().filter(|&s| fits(grid, pos, s)).collect()
}

fn compute_print_time(grid: &[Vec<char>]) -> usize {
    let mut print_time = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let base = match tile {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            print_time += base * (1 + y + 1000 * x);
        }
    }
    print_time
}

fn fill_obvious(grid: &mut Vec<Vec<char>>) -> &Vec<Vec<char>> {
    loop {
        let mut changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                if let [shape] = possible_shapes(grid, (x, y))[..] {
                    grid[y][x] = shape;
                    changed = true;
                }
            }
        }
        if !changed {
            return grid;
        }
    }
}

fn step1(lines: Vec<&str>) -> usize {
    let mut grid: Vec<Vec<char>> = lines.into_iter().map(|f| f.chars().collect()).collect();

    compute_print_time(fill_obvious(&mut grid))
}

const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

struct Board {
    w: usize,
    h: usize,
    open: Vec<bool>,
    n_open: usize,
}

#[derive(Clone)]
struct State {
    edges: Vec<u8>,
    end: Vec<usize>,
    on_count: usize,
}

impl Board {
    fn neighbour(&self, c: usize, d: usize) -> Option<usize> {
        let (x, y) = (c % self.w, c / self.w);
        let nx = x.checked_add_signed(OFFSETS[d].0)?;
        let ny = y.checked_add_signed(OFFSETS[d].1)?;
        if nx >= self.w || ny >= self.h {
            return None;
        }
        let n = ny * self.w + nx;
        self.open[n].then_some(n)
    }

    fn edge_id(&self, c: usize, d: usize) -> usize {
        let size = self.w * self.h;
        match d {
            0 => size + c - self.w,
            1 => size + c,
            2 => c - 1,
            _ => c,
        }
    }

    fn set(&self, st: &mut State, c: usize, d: usize, val: u8, queue: &mut Vec<usize>) -> bool {
        let e = self.edge_id(c, d);
        if st.edges[e] == val {
            return true;
        }
        if st.edges[e] != UNKNOWN {
            return false;
        }
        st.edges[e] = val;
        let n = self.neighbour(c, d).unwrap();
        if val == ON {
            st.on_count += 1;
            let (a, b) = (st.end[c], st.end[n]);
            if a == n {
                // Closing a loop: only valid if it is the full circuit.
                if st.on_count != self.n_open {
                    return false;
                }
            } else {
                st.end[a] = b;
                st.end[b] = a;
                queue.push(a);
                queue.push(b);
            }
        }
        queue.push(c);
        queue.push(n);
        true
    }

    fn check(&self, st: &mut State, c: usize, queue: &mut Vec<usize>) -> bool {
        let (mut on, mut unknown) = (0, 0);
        for d in 0..4 {
            if self.neighbour(c, d).is_some() {
                match st.edges[self.edge_id(c, d)] {
                    ON => on += 1,
                    UNKNOWN => unknown += 1,
                    _ => {}
                }
            }
        }
        if on > 2 || on + unknown < 2 {
            return false;
        }
        if unknown == 0 {
            return true;
        }
        let fill = if on == 2 {
            Some(OFF)
        } else if on + unknown == 2 {
            Some(ON)
        } else {
            None
        };
        if let Some(val) = fill {
            for d in 0..4 {
                if self.neighbour(c, d).is_some()
                    && st.edges[self.edge_id(c, d)] == UNKNOWN
                    && !self.set(st, c, d, val, queue)
                {
                    return false;
                }
            }
        } else if on == 1 && st.on_count + 1 != self.n_open {
            let other = st.end[c];
            for d in 0..4 {
                if self.neighbour(c, d) == Some(other)
                    && st.edges[self.edge_id(c, d)] == UNKNOWN
                    && !self.set(st, c, d, OFF, queue)
                {
                    return false;
                }
            }
        }
        true
    }

    fn propagate(&self, st: &mut State, queue: &mut Vec<usize>) -> bool {
        while let Some(c) = queue.pop() {
            if !self.check(st, c, queue) {
                return false;
            }
        }
        true
    }

    fn pick_branch(&self, st: &State) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize, usize)> = None;
        for c in (0..self.open.len()).filter(|&c| self.open[c]) {
            let mut on = 0;
            let mut unknown = vec![];
            for d in 0..4 {
                if self.neighbour(c, d).is_some() {
                    match st.edges[self.edge_id(c, d)] {
                        ON => on += 1,
                        UNKNOWN => unknown.push(d),
                        _ => {}
                    }
                }
            }
            if unknown.is_empty() {
                continue;
            }
            let score = unknown.len() + if on == 1 { 0 } else { 10 };
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, c, unknown[0]));
            }
        }
        best.map(|(_, c, d)| (c, d))
    }

    fn solve(&self, mut st: State, mut queue: Vec<usize>) -> Option<State> {
        if !self.propagate(&mut st, &mut queue) {
            return None;
        }
        let Some((c, d)) = self.pick_branch(&st) else {
            return (st.on_count == self.n_open).then_some(st);
        };
        for val in [ON, OFF] {
            let mut next = st.clone();
            let mut queue = vec![];
            if self.set(&mut next, c, d, val, &mut queue) {
                if let Some(solved) = self.solve(next, queue) {
                    return Some(solved);
                }
            }
        }
        None
    }
}

fn step2(lines: Vec<&str>) -> usize {
    let mut grid: Vec<Vec<char>> = lines.into_iter().map(|f| f.chars().collect()).collect();
    let (h, w) = (grid.len(), grid[0].len());
    let open: Vec<bool> = grid.iter().flatten().map(|&c| c != '#').collect();
    let n_open = open.iter().filter(|&&o| o).count();
    let board = Board { w, h, open, n_open };
    let mut st = State {
        edges: vec![UNKNOWN; 2 * w * h],
        end: (0..w * h).collect(),
        on_count: 0,
    };

    let mut queue: Vec<usize> = (0..w * h).filter(|&c| board.open[c]).collect();
    for c in 0..w * h {
        let Some(dirs) = tile_dirs(grid[c / w][c % w]) else {
            continue;
        };
        for d in 0..4 {
            let ok = match (dirs[d], board.neighbour(c, d)) {
                (true, None) => false,
                (true, Some(_)) => board.set(&mut st, c, d, ON, &mut queue),
                (false, Some(_)) => board.set(&mut st, c, d, OFF, &mut queue),
                (false, None) => true,
            };
            assert!(ok, "invalid input at cell {c}");
        }
    }

    let st = board.solve(st, queue).expect("no solution");
    for c in (0..w * h).filter(|&c| board.open[c]) {
        let dirs: Vec<bool> = (0..4)
            .map(|d| board.neighbour(c, d).is_some() && st.edges[board.edge_id(c, d)] == ON)
            .collect();
        grid[c / w][c % w] = SHAPES
            .into_iter()
            .find(|&s| tile_dirs(s).unwrap()[..] == dirs[..])
            .unwrap();
    }
    compute_print_time(&grid)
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

    #[test]
    fn step_2_example() {
        let input = "...#..
......
F...F.
L..7..
......
...#..
";
        let result = step2(input.lines().collect());
        assert_eq!(result, 662985);
    }

    #[test]
    fn step_2_big_example() {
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
        let result = step2(input.lines().collect());
        assert_eq!(result, 2663193);
    }
}
