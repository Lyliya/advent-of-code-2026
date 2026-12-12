use core::str;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::io;
use std::io::Read;
use timer;

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Side {
    Top = 0,
    Right = 1,
    Bottom = 2,
    Left = 3,
}

const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

type LevelCosts = HashMap<char, [[Option<usize>; 4]; 4]>;

fn find_opening(grid: &[Vec<char>], side: Side) -> Option<(usize, usize)> {
    let h = grid.len();
    let w = grid[0].len();
    match side {
        Side::Top => (0..w).find(|&c| grid[0][c] == '.').map(|c| (0, c)),
        Side::Bottom => (0..w).find(|&c| grid[h - 1][c] == '.').map(|c| (h - 1, c)),
        Side::Left => (0..h).find(|&r| grid[r][0] == '.').map(|r| (r, 0)),
        Side::Right => (0..h).find(|&r| grid[r][w - 1] == '.').map(|r| (r, w - 1)),
    }
}

fn has_opening(rooms: &HashMap<char, Room>, ch: char, side: Side) -> bool {
    find_opening(&rooms[&ch].mundane, side).is_some()
}

fn opposite_side(side: Side) -> Side {
    match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

fn side_delta(side: Side) -> (isize, isize) {
    match side {
        Side::Top => (-1, 0),
        Side::Bottom => (1, 0),
        Side::Left => (0, -1),
        Side::Right => (0, 1),
    }
}

fn compute_level_0(rooms: &HashMap<char, Room>) -> LevelCosts {
    let mut level0: LevelCosts = HashMap::new();

    for (&ch, room) in rooms {
        let grid = &room.mundane;
        let h = grid.len() as isize;
        let w = grid[0].len() as isize;
        let mut table = [[None; 4]; 4];

        let openings: [Option<(usize, usize)>; 4] = [
            find_opening(grid, Side::Top),
            find_opening(grid, Side::Right),
            find_opening(grid, Side::Bottom),
            find_opening(grid, Side::Left),
        ];

        for start_side in SIDES {
            let Some(start) = openings[start_side as usize] else {
                continue;
            };
            let mut visited = vec![vec![false; w as usize]; h as usize];
            let mut queue = VecDeque::new();
            visited[start.0][start.1] = true;
            queue.push_back((start.0, start.1, 0usize));

            while let Some((r, c, d)) = queue.pop_front() {
                for end_side in SIDES {
                    if openings[end_side as usize] == Some((r, c)) {
                        let cur = table[start_side as usize][end_side as usize];
                        if cur.map_or(true, |prev| d < prev) {
                            table[start_side as usize][end_side as usize] = Some(d);
                        }
                    }
                }

                for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1isize), (0, 1)] {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < h && nc >= 0 && nc < w {
                        let (ur, uc) = (nr as usize, nc as usize);
                        if !visited[ur][uc] && grid[ur][uc] == '.' {
                            visited[ur][uc] = true;
                            queue.push_back((ur, uc, d + 1));
                        }
                    }
                }
            }
        }

        level0.insert(ch, table);
    }

    level0
}

fn compute_next_level(rooms: &HashMap<char, Room>, prev_costs: &LevelCosts) -> LevelCosts {
    let mut next_level: LevelCosts = HashMap::new();

    for (&ch, room) in rooms {
        let tpl = &room.recursive;
        let h = tpl.len() as isize;
        let w = tpl[0].len() as isize;
        let mut table = [[None; 4]; 4];

        for start_side in SIDES {
            let mut best: HashMap<(usize, usize, Side), usize> = HashMap::new();
            let mut heap: BinaryHeap<Reverse<(usize, usize, usize, Side)>> = BinaryHeap::new();

            match start_side {
                Side::Top => {
                    for c in 0..tpl[0].len() {
                        if has_opening(rooms, tpl[0][c], Side::Top) {
                            best.insert((0, c, Side::Top), 0);
                            heap.push(Reverse((0, 0, c, Side::Top)));
                        }
                    }
                }
                Side::Bottom => {
                    let r = tpl.len() - 1;
                    for c in 0..tpl[r].len() {
                        if has_opening(rooms, tpl[r][c], Side::Bottom) {
                            best.insert((r, c, Side::Bottom), 0);
                            heap.push(Reverse((0, r, c, Side::Bottom)));
                        }
                    }
                }
                Side::Left => {
                    for r in 0..tpl.len() {
                        if has_opening(rooms, tpl[r][0], Side::Left) {
                            best.insert((r, 0, Side::Left), 0);
                            heap.push(Reverse((0, r, 0, Side::Left)));
                        }
                    }
                }
                Side::Right => {
                    for r in 0..tpl.len() {
                        let c = tpl[r].len() - 1;
                        if has_opening(rooms, tpl[r][c], Side::Right) {
                            best.insert((r, c, Side::Right), 0);
                            heap.push(Reverse((0, r, c, Side::Right)));
                        }
                    }
                }
            }

            while let Some(Reverse((cost, r, c, entry_s))) = heap.pop() {
                if best.get(&(r, c, entry_s)).copied() != Some(cost) {
                    continue;
                }

                let sub_ch = tpl[r][c];
                let sub_table = &prev_costs[&sub_ch];

                for exit_s in SIDES {
                    let Some(internal_d) = sub_table[entry_s as usize][exit_s as usize] else {
                        continue;
                    };
                    let total_after_sub = cost + internal_d;

                    let outer_sides: [Option<Side>; 4] = [
                        if r == 0 && exit_s == Side::Top {
                            Some(Side::Top)
                        } else {
                            None
                        },
                        if c == tpl[r].len() - 1 && exit_s == Side::Right {
                            Some(Side::Right)
                        } else {
                            None
                        },
                        if r == tpl.len() - 1 && exit_s == Side::Bottom {
                            Some(Side::Bottom)
                        } else {
                            None
                        },
                        if c == 0 && exit_s == Side::Left {
                            Some(Side::Left)
                        } else {
                            None
                        },
                    ];

                    for out_s in outer_sides.into_iter().flatten() {
                        let cur = table[start_side as usize][out_s as usize];
                        if cur.map_or(true, |prev| total_after_sub < prev) {
                            table[start_side as usize][out_s as usize] = Some(total_after_sub);
                        }
                    }

                    let (dr, dc) = side_delta(exit_s);
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < h && nc >= 0 && nc < w {
                        let (ur, uc) = (nr as usize, nc as usize);
                        let enter_next = opposite_side(exit_s);
                        if has_opening(rooms, tpl[ur][uc], enter_next) {
                            let next_cost = total_after_sub + 1;
                            if best
                                .get(&(ur, uc, enter_next))
                                .map_or(true, |&prev| next_cost < prev)
                            {
                                best.insert((ur, uc, enter_next), next_cost);
                                heap.push(Reverse((next_cost, ur, uc, enter_next)));
                            }
                        }
                    }
                }
            }
        }

        next_level.insert(ch, table);
    }

    next_level
}

fn solve_left_to_right(
    rooms: &HashMap<char, Room>,
    tpl: &[Vec<char>],
    final_costs: &LevelCosts,
) -> usize {
    let h = tpl.len() as isize;
    let w = tpl[0].len() as isize;

    let mut best: HashMap<(usize, usize, Side), usize> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(usize, usize, usize, Side)>> = BinaryHeap::new();

    for r in 0..tpl.len() {
        if has_opening(rooms, tpl[r][0], Side::Left) {
            best.insert((r, 0, Side::Left), 0);
            heap.push(Reverse((0, r, 0, Side::Left)));
        }
    }

    let mut ans = usize::MAX;

    while let Some(Reverse((cost, r, c, entry_s))) = heap.pop() {
        if best.get(&(r, c, entry_s)).copied() != Some(cost) {
            continue;
        }
        if cost >= ans {
            continue;
        }

        let sub_ch = tpl[r][c];
        let sub_table = &final_costs[&sub_ch];

        for exit_s in SIDES {
            let Some(internal_d) = sub_table[entry_s as usize][exit_s as usize] else {
                continue;
            };
            let total_after_sub = cost + internal_d;

            if c == tpl[r].len() - 1 && exit_s == Side::Right {
                ans = ans.min(total_after_sub);
            }

            let (dr, dc) = side_delta(exit_s);
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr >= 0 && nr < h && nc >= 0 && nc < w {
                let (ur, uc) = (nr as usize, nc as usize);
                let enter_next = opposite_side(exit_s);
                if has_opening(rooms, tpl[ur][uc], enter_next) {
                    let next_cost = total_after_sub + 1;
                    if best
                        .get(&(ur, uc, enter_next))
                        .map_or(true, |&prev| next_cost < prev)
                    {
                        best.insert((ur, uc, enter_next), next_cost);
                        heap.push(Reverse((next_cost, ur, uc, enter_next)));
                    }
                }
            }
        }
    }

    ans
}

fn parse_rooms(lines: &str) -> HashMap<char, Room> {
    let normalized = lines.replace("\r\n", "\n");
    let mut rooms: HashMap<char, Room> = HashMap::new();
    let splits: Vec<&str> = normalized.split("\n\n\n").collect();

    for split in splits {
        let (title, rest) = split.split_once("\n\n").unwrap();
        let (recursive, mundane) = rest.split_once("\n\n").unwrap();

        let tmp = title.replace("\"", "");
        let tmp = tmp.replace(":", "");
        let (_, room_name) = tmp.split_once(" ").unwrap();

        rooms.insert(
            room_name.chars().next().unwrap(),
            Room {
                recursive: recursive
                    .lines()
                    .map(|line| line.chars().collect())
                    .collect(),
                mundane: mundane.lines().map(|line| line.chars().collect()).collect(),
            },
        );
    }

    rooms
}

fn step1(lines: &str) -> usize {
    let rooms = parse_rooms(lines);
    let mut costs = compute_level_0(&rooms);

    for _ in 0..8 {
        costs = compute_next_level(&rooms, &costs);
    }

    solve_left_to_right(&rooms, &rooms[&'T'].recursive, &costs)
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read stdin");

    let (step1_answer, step1_time) = timer::measure(|| step1(&input));

    println!("Step 1 answer: {}, in {:?}", step1_answer, step1_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn step_1_example() {
        assert_eq!(step1(EXAMPLE_INPUT), 19472200);
    }
}
