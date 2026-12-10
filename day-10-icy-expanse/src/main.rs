use core::str;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::io::Read;
use std::{io, println, vec};
use timer;

#[derive(Eq, PartialEq)]
struct State {
    cost: usize,
    y: usize,
    x: usize,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

struct Directions;

impl Directions {
    const RIGHT: (isize, isize) = (0, 1);
    const DOWN: (isize, isize) = (1, 0);
    const LEFT: (isize, isize) = (0, -1);
    const UP: (isize, isize) = (-1, 0);
}

// Right Down Left Up
const DIRECTIONS: [(isize, isize); 4] = [
    Directions::LEFT,
    Directions::UP,
    Directions::RIGHT,
    Directions::DOWN,
];

fn dijkstra(
    grid: &Vec<Vec<char>>,
    start: (usize, usize),
    end: (usize, usize),
) -> Option<(usize, Vec<(usize, usize)>)> {
    let mut heap = BinaryHeap::from([State {
        cost: 0,
        y: start.0,
        x: start.1,
    }]);
    let mut distances = HashMap::new();
    let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let y_max = grid.len() - 1;
    let x_max = grid[0].len() - 1;

    distances.insert(start, 0);

    while let Some(State { cost, y, x }) = heap.pop() {
        if let Some(&old) = distances.get(&(y, x)) {
            if cost > old {
                continue;
            }
        }

        if (y, x) == end {
            let mut stack = vec![((y, x))];
            let mut path: Vec<(usize, usize)> = vec![];

            while let Some(pos) = stack.pop() {
                if let Some(prev) = came_from.get(&pos) {
                    path.push(*prev);
                    stack.push(*prev);
                }
            }

            path.reverse();
            path.push(end);
            return Some((cost, path));
        }

        for dir in DIRECTIONS.into_iter() {
            let new_y = y as isize + dir.0;
            let new_x = x as isize + dir.1;

            if new_y >= 0
                && new_y <= y_max as isize
                && new_x >= 0
                && new_x <= x_max as isize
                && grid[new_y as usize][new_x as usize] != '#'
            {
                let new_cost = cost + 1;
                let new_position = (new_y as usize, new_x as usize);

                match distances.get(&(new_position)) {
                    Some(&old) if new_cost > old => (),
                    Some(&old) if new_cost == old => {
                        came_from.entry(new_position).or_insert((y, x));
                    }
                    _ => {
                        came_from.insert(new_position, (y, x));
                        distances.insert(new_position, new_cost);
                        heap.push(State {
                            cost: new_cost,
                            y: new_position.0,
                            x: new_position.1,
                        });
                    }
                }
            }
        }
    }

    None
}

#[derive(Eq, PartialEq)]
struct AllState {
    cost: usize,
    priority: usize,
    positions: Vec<(usize, usize)>,
}

impl Ord for AllState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| other.cost.cmp(&self.cost))
    }
}

impl PartialOrd for AllState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn distances_to_end(grid: &Vec<Vec<char>>, end: (usize, usize)) -> HashMap<(usize, usize), usize> {
    let mut dist = HashMap::from([(end, 0)]);
    let mut queue = VecDeque::from([end]);

    while let Some((y, x)) = queue.pop_front() {
        let d = dist[&(y, x)];
        for dir in DIRECTIONS.into_iter() {
            let new_y = (y as isize + dir.0) as usize;
            let new_x = (x as isize + dir.1) as usize;
            if grid[new_y][new_x] != '#' && !dist.contains_key(&(new_y, new_x)) {
                dist.insert((new_y, new_x), d + 1);
                queue.push_back((new_y, new_x));
            }
        }
    }

    dist
}

fn a_star_all(grids: &Vec<(Vec<Vec<char>>, (usize, usize), (usize, usize))>) -> Option<usize> {
    let distances: Vec<_> = grids
        .iter()
        .map(|(grid, _, end)| distances_to_end(grid, *end))
        .collect();
    let heuristic_all = |positions: &Vec<(usize, usize)>| {
        positions
            .iter()
            .enumerate()
            .map(|(i, pos)| distances[i][pos])
            .max()
            .unwrap_or(0)
    };

    let start: Vec<(usize, usize)> = grids.iter().map(|(_, start, _)| *start).collect();
    let mut heap = BinaryHeap::from([AllState {
        cost: 0,
        priority: heuristic_all(&start),
        positions: start.clone(),
    }]);
    let mut g_scores = HashMap::new();
    g_scores.insert(start, 0);

    while let Some(AllState {
        cost,
        priority,
        positions,
    }) = heap.pop()
    {
        if let Some(&old) = g_scores.get(&positions) {
            if cost > old {
                continue;
            }
        }

        if priority == cost {
            return Some(cost);
        }

        for dir in DIRECTIONS.into_iter() {
            let new_positions: Vec<(usize, usize)> = positions
                .iter()
                .enumerate()
                .map(|(i, &(y, x))| {
                    let new_y = (y as isize + dir.0) as usize;
                    let new_x = (x as isize + dir.1) as usize;
                    if grids[i].0[new_y][new_x] != '#' {
                        (new_y, new_x)
                    } else {
                        (y, x)
                    }
                })
                .collect();

            let new_cost = cost + 1;
            match g_scores.get(&new_positions) {
                Some(&old) if new_cost >= old => (),
                _ => {
                    g_scores.insert(new_positions.clone(), new_cost);
                    heap.push(AllState {
                        cost: new_cost,
                        priority: new_cost + heuristic_all(&new_positions),
                        positions: new_positions,
                    });
                }
            }
        }
    }

    None
}

fn find_sub_grids(grid: &[Vec<char>]) -> Vec<Vec<Vec<char>>> {
    let h = grid.len() - 1;
    let mut pos = vec![];

    let mut start: (usize, usize) = (0, 0);
    for x in 1..grid[0].len() {
        let mut full = true;
        for y in 1..h {
            if grid[y][x] != '#' {
                full = false;
                break;
            }
        }
        if full {
            pos.push((start, (h, x)));
            start = (0, x);
        }
    }

    let mut grids: Vec<_> = vec![];
    for (start, end) in pos {
        let mut subgrid: Vec<_> = vec![];
        for y in start.0..end.0 {
            let mut l = vec![];
            for x in start.1..end.1 {
                l.push(grid[y][x]);
            }
            l.push('#');
            subgrid.push(l);
        }
        let b = vec!['#'; end.1 - start.1 + 1];
        subgrid.push(b);
        grids.push(subgrid);
    }

    grids
}

fn find_start_end(grid: &Vec<Vec<char>>) -> ((usize, usize), (usize, usize)) {
    let mut start = (0, 0);
    let mut end = (0, 0);

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '@' {
                start = (y, x);
            } else if grid[y][x] == 'S' {
                end = (y, x);
            }
        }
    }

    (start, end)
}

fn step1(lines: Vec<&str>) -> usize {
    let mut answer = 1;
    let grids: Vec<Vec<char>> = lines
        .into_iter()
        .map(|f| f.trim().chars().collect())
        .collect();

    let grids = grids.split(|v| v.len() == 0);

    for grid in grids {
        let subgrids = find_sub_grids(&grid);
        let mut grid_cost = 0;

        for subgrid in subgrids {
            let (start, end) = find_start_end(&subgrid);
            let (cost, _) = dijkstra(&subgrid.to_vec(), start, end).unwrap();
            grid_cost += cost;
        }
        answer *= grid_cost;
    }

    answer
}

fn step2(lines: Vec<&str>) -> usize {
    let mut answer = 1;

    let grids: Vec<Vec<char>> = lines
        .into_iter()
        .map(|f| f.trim().chars().collect())
        .collect();

    let grids = grids.split(|v| v.len() == 0);
    for grid in grids {
        let subgrids = find_sub_grids(&grid);
        let mut robots = vec![];
        for subgrid in subgrids {
            let (start, end) = find_start_end(&subgrid);
            robots.push((subgrid, start, end));
        }
        answer *= a_star_all(&robots).unwrap();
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
    use std::assert_eq;

    #[test]
    fn step_1_example() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
        let result = step1(input.lines().collect());
        assert_eq!(result, 48384);
    }

    #[test]
    fn step_2_example() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
        let result = step2(input.lines().collect());
        assert_eq!(result, 21 * 16 * 34);
    }
}
