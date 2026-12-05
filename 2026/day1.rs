use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    // Read input, split by lines, convert to signed 32-bit ints
    let input: Vec<i32> = fs::read_to_string("./day1.txt")?
        .split("\n")
        .map(|n| n.parse().unwrap_or_default())
        .filter(|n: &i32| n.is_positive())
        .collect();

    // Place them to HashMap where each number is a key and value how many times it appears
    let mut distribution: HashMap<i32, i32> = HashMap::new();
    distribution.reserve(input.len());
    input.iter().for_each(|nbr| {
        distribution
            .entry(*nbr)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    });

    // Turn it into a vector of tuples that can be sorted by appereance
    let mut sorted: Vec<(_, _)> = distribution.iter().collect();
    sorted.sort_unstable_by_key(|&(_k, v)| *v);

    // Take product of last 3 (most common) and first 3 (least common)
    let sum_1: i32 = sorted.iter().rev().take(3).map(|tuple| tuple.0).product();
    let sum_2: i32 = sorted.iter().take(3).map(|tuple| tuple.0).product();
    let result: (i32, i32) = (sum_1, sum_2);

    // Print input, input sorted & result
    println!("{:?}\n------\n{:?}\n------\n{:?}", input, sorted, result);
    Ok(())
}
