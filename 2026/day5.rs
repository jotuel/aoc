use ::std::fs;
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Debug)]
enum Operation {
    Division(i32),
    Multiply(i32),
    Octal,
    Transform((i32, i32)),
    Backspace,
    Value(i32),
    Invalid,
}

impl Operation {
    fn perform(self: Self, input: i32) -> i32 {
        match self {
            Operation::Octal => format!("{:o}", input).parse::<i32>().unwrap(),
            Operation::Division(divider) => input / divider,
            Operation::Value(val) => input * 10 + val,
            Operation::Backspace => input / 10,
            Operation::Transform(replace) => input
                .to_string()
                .replace(&replace.0.to_string(), &replace.1.to_string())
                .parse()
                .unwrap(),
            Operation::Multiply(multiplier) => input * multiplier,
            Operation::Invalid => 0,
        }
    }
}

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        let oper = value.trim_matches(['[', ']', '\n']);
        if oper == "bksp" {
            Operation::Backspace
        } else if oper == "oct" {
            Operation::Octal
        } else if let Some((a, b)) = oper.split_once("->") {
            Operation::Transform((a.parse().unwrap(), b.parse().unwrap()))
        } else if let Some(nbr) = oper.strip_prefix('*') {
            Operation::Multiply(nbr.parse().unwrap())
        } else if let Some(nbr) = oper.strip_prefix('/') {
            Operation::Division(nbr.parse().unwrap())
        } else if let Ok(nbr) = oper.parse() {
            Operation::Value(nbr)
        } else {
            Operation::Invalid
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let binding = fs::read_to_string("./day5.txt")?;
    let input: Vec<&str> = binding.split(" ").filter(|op| !op.is_empty()).collect();
    let result_1 = solve_first(input.clone());
    let result_2 = solve_second(input.clone());
    println!("{:?}\n{}, {}", input, result_1, result_2);
    Ok(())
}

fn solve_first(input: Vec<&str>) -> i32 {
    let operations = parse_to_operations(input);
    let mut unique: HashSet<i32> = HashSet::new();
    unique.insert(0);
    for op in operations.iter() {
        let v = op.perform(0);
        unique.insert(v);
        for op1 in operations.iter() {
            let v1 = op1.perform(v);
            unique.insert(v1);
            for op2 in operations.iter() {
                let v2 = op2.perform(v1);
                unique.insert(v2);
            }
        }
    }
    unique.iter().sum()
}

fn solve_second(input: Vec<&str>) -> i32 {
    let operations = parse_to_operations(input);
    let mut unique: HashSet<i32> = HashSet::new();
    let mut queue: VecDeque<i32> = VecDeque::new();
    unique.insert(0);
    queue.push_back(0);

    while let Some(val) = queue.pop_front() {
        for op in &operations {
            let next = perform_with_limit(op, val);
            if unique.insert(next) {
                queue.push_back(next);
            }
        }
    }
    unique.iter().sum()
}

fn perform_with_limit(op: &Operation, input: i32) -> i32 {
    let candidate = op.perform(input);
    if candidate >= 10_000 {
        input
    } else {
        candidate
    }
}

fn parse_to_operations(input: Vec<&str>) -> Vec<Operation> {
    let mut operations: Vec<Operation> = Vec::new();
    for op in input {
        let operation = op.into();
        operations.push(operation);
    }
    operations
}

#[test]
fn examples() {
    let input = vec!["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"];
    assert_eq!(solve_first(input.clone()), 4268);
    assert_eq!(solve_second(input), 35332647);
}
