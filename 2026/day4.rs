use ::std::fs;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let binding = fs::read("./day4.txt")?;
    let input: Vec<String> = binding
        .split(|c| *c == b'\n')
        .map(|s| String::from_utf8_lossy(s).to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let result_1 = input
        .iter()
        .fold(0, |acc, bc| acc + count_instructions(bc.to_string()));
    let input: String = input.join("");
    let result_2 = count_instructions(input.clone());
    let result = (result_1, result_2);
    println!("{:?}", result);
    Ok(())
}

fn matches_period_k(s: &str, k: usize) -> bool {
    let mut slots = vec![None; k];
    for (i, ch) in s.chars().enumerate() {
        if ch == '?' {
            continue;
        }
        match slots[i % k] {
            Some(prev) if prev != ch => return false,
            None => slots[i % k] = Some(ch),
            _ => {}
        }
    }
    true
}

fn count_instructions(barcode: String) -> i32 {
    (1..=barcode.len())
        .find(|&k| matches_period_k(&barcode, k))
        .unwrap_or(1) as i32
}

#[test]
fn first_puzzle() {
    let input: String = "??b?????".to_string();
    assert_eq!(count_instructions(input), 1);

    let input: String = "o??v???y".to_string();
    assert_eq!(count_instructions(input), 5);

    let input: String = "??bg?v??".to_string();
    assert_eq!(count_instructions(input), 4);
}

#[test]
fn second_puzzle() {
    let input: String =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".to_string();
    assert_eq!(count_instructions(input), 16);
}
