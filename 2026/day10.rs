use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input: String = fs::read_to_string("./day10.txt")?;
    let grids = to_grids(&input);
    let summed_path_lens = find_paths(&grids);
    let result_1: usize = summed_path_lens.iter().product();
    let shared_lens = shared_state_paths(&grids);
    let result_2: usize = shared_lens.iter().product();
    let result = (result_1, result_2);
    println!("{:?}", result);
    Ok(())
}

fn to_grids(input: &String) -> Vec<Vec<&[u8]>> {
    let mut grids = Vec::new();
    for block in input.trim().split("\n\n") {
        let grid: Vec<&[u8]> = block.lines().map(str::as_bytes).collect();
        grids.push(grid);
    }
    grids
}

fn find_distance(grid: &Vec<&[u8]>, cur_pos: (usize, usize), grid_size: (usize, usize)) -> usize {
    let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
    queue.push_front((cur_pos.0, cur_pos.1, 0));
    let mut visited = vec![vec![false; grid_size.1]; grid_size.0];
    visited[cur_pos.0][cur_pos.1] = true;
    while let Some((r, c, dist)) = queue.pop_front() {
        if grid[r][c] == b'S' {
            return dist;
        }
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                if let Some(&cell) = grid.get(nr).and_then(|row| row.get(nc)) {
                    if cell != b'#' && !visited[nr][nc] {
                        visited[nr][nc] = true;
                        queue.push_back((nr, nc, dist + 1));
                    }
                }
            }
        }
    }
    0
}

fn dist_to_shelters(grid: &[&[u8]], s_pos: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut queue = VecDeque::new();

    for &(r, c) in s_pos {
        dist[r][c] = 0;
        queue.push_back((r, c));
    }

    while let Some((r, c)) = queue.pop_front() {
        let next_d = dist[r][c] + 1;
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                if let Some(&cell) = grid.get(nr).and_then(|row| row.get(nc)) {
                    if cell != b'#' && next_d < dist[nr][nc] {
                        dist[nr][nc] = next_d;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
    }

    dist
}

fn a_star(grid: &[&[u8]], r_pos: &[(usize, usize)], s_pos: &[(usize, usize)]) -> usize {
    let dist_to_s = dist_to_shelters(grid, s_pos);
    let heuristic = |state: &[(usize, usize)]| -> usize {
        state
            .iter()
            .map(|&(r, c)| dist_to_s[r][c])
            .max()
            .unwrap_or(0)
    };

    let start = r_pos.to_vec();
    let mut heap = BinaryHeap::new();
    let mut best_g: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();

    heap.push(Reverse((heuristic(&start), 0, start.clone())));
    best_g.insert(start, 0);

    while let Some(Reverse((_, g, state))) = heap.pop() {
        if state.iter().all(|&(r, c)| grid[r][c] == b'S') {
            return g;
        }
        if g > *best_g.get(&state).unwrap_or(&usize::MAX) {
            continue;
        }

        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let next_state: Vec<(usize, usize)> = state
                .iter()
                .map(|&(r, c)| {
                    if let (Some(nr), Some(nc)) =
                        (r.checked_add_signed(dr), c.checked_add_signed(dc))
                    {
                        if let Some(&cell) = grid.get(nr).and_then(|row| row.get(nc)) {
                            if cell != b'#' {
                                return (nr, nc);
                            }
                        }
                    }
                    (r, c)
                })
                .collect();

            let next_g = g + 1;
            if next_g < *best_g.get(&next_state).unwrap_or(&usize::MAX) {
                let f = next_g + heuristic(&next_state);
                best_g.insert(next_state.clone(), next_g);
                heap.push(Reverse((f, next_g, next_state)));
            }
        }
    }

    0
}

fn shared_state_paths(grids: &[Vec<&[u8]>]) -> Vec<usize> {
    let mut lengths = Vec::new();
    for grid in grids {
        let mut r_pos = Vec::new();
        let mut s_pos = Vec::new();
        let rows = grid.len();
        let cols = grid[0].len();
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == b'@' {
                    r_pos.push((r, c));
                } else if grid[r][c] == b'S' {
                    s_pos.push((r, c));
                }
            }
        }
        let instructions = a_star(grid, &r_pos, &s_pos);
        lengths.push(instructions);
    }
    lengths
}

fn find_paths(grids: &[Vec<&[u8]>]) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut summed_lengths = Vec::new();
    for grid in grids {
        let rows = grid.len();
        let cols = grid[0].len();
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == b'@' {
                    let x = find_distance(grid, (r, c), (rows, cols));
                    lengths.push(x);
                }
            }
        }
        let sum = lengths.iter().sum();
        summed_lengths.push(sum);
        lengths.clear();
    }
    summed_lengths
}

#[test]
fn robots_to_shelter() {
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
#########################"
        .to_string();

    let grids = to_grids(&input);
    let paths = find_paths(&grids);
    let mut res: usize = paths.iter().product();
    assert_eq!(res, 48384);
    let shared = shared_state_paths(&grids);
    res = shared.iter().product();
    assert_eq!(res, 21 * 16 * 34);
}
