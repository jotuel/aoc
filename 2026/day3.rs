use ::std::fs;
use std::collections::HashSet;

#[derive(Hash, Eq, PartialEq, Debug)]
struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let binding = fs::read("./day3.txt")?;
    let input: Vec<&[u8]> = binding.split(|c| *c == b'\n').collect();
    let trees = extract_trees(input);
    let result_1 = count_squares(&trees);
    let result_2 = count_rotated_squares(trees);
    let result = (result_1, result_2);
    println!("{:?}", result);
    Ok(())
}

fn count_rotated_squares(trees: HashSet<Point>) -> usize {
    trees
        .iter()
        .map(|p1| {
            trees
                .iter()
                .filter(|&p2| {
                    if p1 == p2 {
                        return false;
                    }
                    let dx = p2.x as isize - p1.x as isize;
                    let dy = p2.y as isize - p1.y as isize;
                    let (x3, y3) = (p2.x as isize - dy, p2.y as isize + dx);
                    let (x4, y4) = (p1.x as isize - dy, p1.y as isize + dx);
                    x3 >= 0
                        && y3 >= 0
                        && y4 >= 0
                        && x4 >= 0
                        && trees.contains(&Point::new(x3 as usize, y3 as usize))
                        && trees.contains(&Point::new(x4 as usize, y4 as usize))
                })
                .count()
        })
        .sum::<usize>()
        / 4
}

fn extract_trees(input: Vec<&[u8]>) -> HashSet<Point> {
    let mut trees = HashSet::new();
    let mut row: usize = 0;
    for rows in input {
        rows.iter()
            .enumerate()
            .filter(|l| *l.1 == b'#')
            .for_each(|tree| _ = trees.insert(Point::new(row, tree.0)));
        row += 1;
    }
    trees
}

fn count_squares(trees: &HashSet<Point>) -> usize {
    trees.iter().fold(0, |acc, p1| {
        acc + trees
            .iter()
            .filter(|p2| {
                p2.x > p1.x
                    && p2.y > p1.y
                    && (p2.x - p1.x) == (p2.y - p1.y)
                    && trees.contains(&Point::new(p1.x, p2.y))
                    && trees.contains(&Point::new(p2.x, p1.y))
            })
            .count()
    })
}

#[test]
fn test_count_squares_one() {
    let data = "#...#
.....
.....
.....
#...#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 1);

    let data = ".#..#
.....
.....
.#..#
.....
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 1);

    let data = ".....
.....
.##..
.##..
.....
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 1);

    let data = "#.###
.##.#
##.##
.#.#.
.##.#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 1);
}

#[test]
fn test_count_squares_two() {
    let data = "#..#
.##.
.##.
#..#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 2);

    let data = "#...#
.....
..#.#
.....
#.#.#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 2);

    let data = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 2);

    let data = ".##..
.##.#
.....
#.##.
..##.
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 2);
}

#[test]
fn test_count_squares_five() {
    let data = "#.#.#
.....
#.#.#
.....
#.#.#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 5);
}

#[test]
fn test_count_squares_thirty() {
    let data = "#####
#####
#####
#####
#####
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_squares(&extract_trees(input)), 30);
}

#[test]
fn test_rotated_squares_one() {
    let data = "#...#
.....
.....
.....
#...#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 1);

    let data = ".#...
....#
.....
#....
...#.
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 1);

    let data = "..#..
.....
#...#
.....
..#..
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 1);

    let data = "....#..
.......
#......
.......
......#
.......
..#....
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 1);
}

#[test]
fn test_rotated_squares_six() {
    let data = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 6);

    let data = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 6);
}

#[test]
fn test_rotated_squares_five() {
    let data = "#.###
.##.#
##.##
.#.#.
.##.#
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 5);
}

#[test]
fn test_rotated_squares_196() {
    let data = "#######
#######
#######
#######
#######
#######
#######
";
    let input: Vec<&[u8]> = data.as_bytes().split(|c| *c == b'\n').collect();
    assert_eq!(count_rotated_squares(extract_trees(input)), 196);
}
