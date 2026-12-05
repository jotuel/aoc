use std::fs;

#[derive(Copy, Clone)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

enum FarthestDistanceOrdering {
    R,
    V,
    B,
    G,
    Y,
    O,
}

impl From<u8> for FarthestDistanceOrdering {
    fn from(value: u8) -> Self {
        match value {
            b'r' => FarthestDistanceOrdering::R,
            b'o' => FarthestDistanceOrdering::O,
            b'y' => FarthestDistanceOrdering::Y,
            b'g' => FarthestDistanceOrdering::G,
            b'b' => FarthestDistanceOrdering::B,
            b'v' => FarthestDistanceOrdering::V,
            _ => panic!(),
        }
    }
}

impl From<u8> for Waypoint {
    fn from(value: u8) -> Self {
        match value {
            b'r' => Waypoint::R,
            b'o' => Waypoint::O,
            b'y' => Waypoint::Y,
            b'g' => Waypoint::G,
            b'b' => Waypoint::B,
            b'v' => Waypoint::V,
            _ => panic!(),
        }
    }
}

fn distance(instructions: &[u8]) -> i32 {
    let mut distance = 0;
    let mut current_point = Waypoint::R;
    for instruction in instructions {
        let next_point = Waypoint::from(*instruction);
        distance += if current_point.clone() as i32 == next_point.clone() as i32 {
            6
        } else if (current_point.clone() as i32) < next_point.clone() as i32 {
            next_point as i32 - current_point as i32
        } else {
            6 - (current_point as i32 - next_point as i32)
        };
        current_point = next_point;
    }
    distance
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let mut input: Vec<u8> = fs::read("./day2.txt")?;
    _ = input.pop();
    let result_1;
    let mut index = 0;
    loop {
        if input[index] == b'r' {
            result_1 = distance(input.split_at(index).1);
            break;
        }
        index += 1;
    }
    input.sort_by_key(|k| FarthestDistanceOrdering::from(*k) as i32);
    let result_2 = distance(&input);
    let result = (result_1, result_2);
    println! {"{:?}", result};
    Ok(())
}

#[test]
fn test_distance_calculus() {
    assert_eq!(distance(&[b'v', b'b', b'g', b'y', b'o', b'r']), 30);
    assert_eq!(distance(&[b'r', b'o', b'y', b'g', b'b', b'v']), 11);
    assert_eq!(distance(&[b'v', b'v', b'v', b'v', b'v', b'v']), 35);
}

#[test]
fn is_furthest_distance() {
    let mut input = vec![b'v', b'r', b'v', b'b', b'v', b'g'];
    let mut input1 = vec![b'g', b'r', b'o', b'o', b'v', b'y', b'y', b'o', b'y', b'o'];
    let mut input2 = vec![
        b'r', b'o', b'y', b'g', b'b', b'v', b'r', b'o', b'y', b'g', b'b', b'v', b'r', b'o', b'y',
        b'g', b'b', b'v',
    ];

    input.sort_by_key(|k| FarthestDistanceOrdering::from(*k) as i32);
    input1.sort_by_key(|k| FarthestDistanceOrdering::from(*k) as i32);
    input2.sort_by_key(|k| FarthestDistanceOrdering::from(*k) as i32);

    assert_eq!(distance(&input), 33);
    assert_eq!(distance(&input1), 55);
    assert_eq!(distance(&input2), 103);
}
