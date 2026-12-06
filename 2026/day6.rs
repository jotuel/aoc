use ::std::fs;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct Light {
    pub index: i32,
    pub connections: Vec<i32>,
}

impl Light {
    fn new(index: i32, connections: Vec<i32>) -> Self {
        Self { index, connections }
    }
}

const TRANSFORMATIONS: [fn(i32, i32) -> (i32, i32); 8] = [
    |r, c| (r, c),
    |r, c| (r, -c),
    |r, c| (-r, c),
    |r, c| (-r, -c),
    |r, c| (c, r),
    |r, c| (c, -r),
    |r, c| (-c, r),
    |r, c| (-c, -r),
];

const TRANSFORMATION: &str = "1,47,30
2,29,59
3,56,35";

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input: String = fs::read_to_string("./day6.txt")?;
    let rows: Vec<&str> = input.split("\n").filter(|s| s.len() > 0).collect();
    let lights = parse_to_lights(rows.clone());
    let (row, mut visited) = first_row(&lights);
    let mut grid = vec![row];
    grid = fill_grid(&mut grid, &lights, &mut visited);
    let result_1 = grid[grid.len() / 2][grid[0].len() / 2];
    let id = 2026;
    let position = id_to_pos(&grid, id);

    let result_2 = adjusted_coordinates_for_position(&grid, TRANSFORMATION.to_string(), position);

    print!("{:?}, {:?}, {}, {:?}", rows, grid, result_1, result_2);
    Ok(())
}

fn id_to_pos(grid: &Vec<Vec<i32>>, id: i32) -> (i32, i32) {
    for (r, row) in grid.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            if val == id {
                return (r as i32, c as i32);
            }
        }
    }
    unreachable!("oops");
}

fn fill_grid(
    grid: &mut Vec<Vec<i32>>,
    lights: &HashMap<i32, Light>,
    visited: &mut HashSet<i32>,
) -> Vec<Vec<i32>> {
    loop {
        let prev = grid.last().unwrap();
        let mut next = Vec::with_capacity(prev.len());

        for &above in prev {
            if let Some(&below) = lights
                .get(&above)
                .unwrap()
                .connections
                .iter()
                .find(|n| !visited.contains(n))
            {
                visited.insert(below);
                next.push(below);
            }
        }

        if next.is_empty() {
            break;
        }
        grid.push(next);
    }
    grid.to_vec()
}

fn first_row(lights: &HashMap<i32, Light>) -> (Vec<i32>, HashSet<i32>) {
    let mut visited: HashSet<i32> = HashSet::new();
    let corner = lights
        .values()
        .find(|con| con.connections.len() == 2)
        .unwrap()
        .index;

    let mut row = vec![corner];
    let mut neighbor = lights.get(&corner).unwrap().connections[0];
    visited.insert(corner);
    visited.insert(neighbor);
    row.push(neighbor);

    while lights.get(&neighbor).unwrap().connections.len() > 2 {
        neighbor = *lights
            .get(&neighbor)
            .unwrap()
            .connections
            .iter()
            .find(|n| !visited.contains(n) && lights.get(*n).unwrap().connections.len() <= 3)
            .unwrap();
        visited.insert(neighbor);
        row.push(neighbor);
    }
    (row, visited)
}

fn adjusted_coordinates_for_position(
    grid: &Vec<Vec<i32>>,
    transformation: String,
    target: (i32, i32),
) -> (i32, i32) {
    let anchors: Vec<((i32, i32), (i32, i32))> = transformation
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let nbrs: Vec<i32> = l
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.trim().parse().unwrap())
                .collect();
            (id_to_pos(grid, nbrs[0]), (nbrs[1], nbrs[2]))
        })
        .collect();

    for f in TRANSFORMATIONS {
        let (u0, v0) = f(anchors[0].0.0, anchors[0].0.1);
        let (tx, ty) = (anchors[0].1.0 - u0, anchors[0].1.1 - v0);

        let matches = anchors.iter().all(|&((r, c), (rx, ry))| {
            let (u, v) = f(r, c);
            u + tx == rx && v + ty == ry
        });

        if matches {
            let (u, v) = f(target.0, target.1);
            return (u + tx, v + ty);
        }
    }
    unreachable!("oops2")
}

#[cfg(test)]
const TEST: &str = "1,11,20
2,10,22
3,12,20";

fn parse_to_lights(rows: Vec<&str>) -> HashMap<i32, Light> {
    let mut lights: HashMap<i32, Light> = HashMap::new();

    for row in rows {
        if let Some((left, right)) = row.split_once('-') {
            let from: i32 = left.parse().unwrap();
            for n in right.split(',') {
                let to: i32 = n.parse().unwrap();
                lights
                    .entry(from)
                    .or_insert_with(|| Light::new(from, Vec::new()))
                    .connections
                    .push(to);
                lights
                    .entry(to)
                    .or_insert_with(|| Light::new(to, Vec::new()))
                    .connections
                    .push(from);
            }
        }
    }
    lights
}

#[test]
fn middle_light() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let rows: Vec<&str> = input.split("\n").filter(|s| s.len() > 0).collect();
    let lights = parse_to_lights(rows.clone());
    let (row, mut visited) = first_row(&lights);
    let mut grid = vec![row];
    grid = fill_grid(&mut grid, &lights, &mut visited);
    assert_eq!(grid[grid.len() / 2][grid[0].len() / 2], 6);
}

#[test]
fn corrected_positioning() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let rows: Vec<&str> = input.split("\n").filter(|s| s.len() > 0).collect();
    let lights = parse_to_lights(rows.clone());
    let (row, mut visited) = first_row(&lights);
    let mut grid = vec![row];
    grid = fill_grid(&mut grid, &lights, &mut visited);
    let pos = id_to_pos(&grid, 7);
    assert_eq!(
        adjusted_coordinates_for_position(&grid, TEST.to_string(), pos),
        (12, 22)
    );
}
