use ::std::fs;
use std::cmp::Ordering;

type Condition = Option<(isize, Ordering)>;
type Step = (isize, isize, Condition);

#[derive(Copy, Clone)]
struct AccRange {
    lo: isize,
    hi: isize,
    count: isize,
}

impl AccRange {
    fn apply(self, step_sign: isize, step_val: isize) -> Self {
        let a = step_sign * self.lo + step_val;
        let b = step_sign * self.hi + step_val;
        AccRange {
            lo: a.min(b),
            hi: a.max(b),
            count: self.count,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input: String = fs::read_to_string("./day11.txt")?;
    let steps = input_into_steps(&input);
    println!("{}", run(steps.clone(), 2026));
    let ranges = compute_ranges(steps);
    let items = ranges
        .iter()
        .find(|r| (r.lo..=r.hi).contains(&2026))
        .map_or(0, |r| r.count);
    print!("{}", items);
    Ok(())
}

fn compute_ranges(steps: impl IntoIterator<Item = Step>) -> Vec<AccRange> {
    let mut ranges = vec![AccRange {
        lo: -10_isize.pow(15),
        hi: 10_isize.pow(15),
        count: 1,
    }];
    let mut len = 1;
    for (step_sign, step_val, cond) in steps {
        let mut next = Vec::with_capacity(ranges.len());
        for r in &ranges {
            let Some((rhs, ord)) = cond else {
                next.push(r.apply(step_sign, step_val));
                continue;
            };

            let (true_range, false_range) = match ord {
                Ordering::Less => ((r.lo, r.hi.min(rhs - 1)), (r.lo.max(rhs), r.hi)),
                Ordering::Greater => ((r.lo.max(rhs + 1), r.hi), (r.lo, r.hi.min(rhs))),
                _ => todo!(),
            };

            if true_range.0 <= true_range.1 {
                next.push(
                    AccRange {
                        lo: true_range.0,
                        hi: true_range.1,
                        count: r.count,
                    }
                    .apply(step_sign, step_val),
                );
            }
            if false_range.0 <= false_range.1 {
                next.push(AccRange {
                    lo: false_range.0,
                    hi: false_range.1,
                    count: r.count,
                });
            }
            len = ranges.len();
        }
        ranges = {
            let mut events = Vec::with_capacity(len * 2);
            for r in next {
                events.push((r.lo, r.count));
                events.push((r.hi + 1, -r.count));
            }
            events.sort_unstable_by_key(|&(x, _)| x);
            let mut merged: Vec<AccRange> = Vec::new();
            let mut count = 0;
            let mut i = 0;
            while i < events.len() {
                let x = events[i].0;
                while i < events.len() && events[i].0 == x {
                    count += events[i].1;
                    i += 1;
                }
                if count > 0 && i < events.len() {
                    let next_x = events[i].0;
                    if let Some(last) = merged.last_mut() {
                        if last.hi + 1 == x && last.count == count {
                            last.hi = next_x - 1;
                            continue;
                        }
                    }
                    merged.push(AccRange {
                        lo: x,
                        hi: next_x - 1,
                        count,
                    });
                }
            }
            merged
        };
    }
    ranges
}

fn parse_condition(s: &str) -> (isize, Ordering) {
    let mut parts = s.split_whitespace();
    let _acc = parts.next();
    let ord = match parts.next().unwrap() {
        "<" => Ordering::Less,
        ">" => Ordering::Greater,
        _ => todo!(),
    };
    let rhs = parts.next().unwrap().parse::<isize>().unwrap();
    (rhs, ord)
}

fn parse_expression(s: &str) -> (isize, isize) {
    let mut sign = 1;
    let value;
    let mut parts = s.split_whitespace().into_iter();
    let rhs = match parts.next().unwrap() {
        "acc" => None,
        val => Some(val.parse::<isize>().unwrap()),
    };
    match parts.next().unwrap() {
        "+" => {
            value = parts.next().unwrap().parse::<isize>().unwrap();
        }
        "-" => {
            if rhs.is_none() {
                value = -parts.next().unwrap().parse::<isize>().unwrap();
            } else {
                sign = -1;
                value = rhs.unwrap();
            }
        }
        _ => panic!(),
    };

    (sign, value)
}

fn input_into_steps(input: &String) -> Vec<Step> {
    input
        .lines()
        .map(|line| {
            if line.is_empty() {
                return (1, 0, None);
            };
            let trimmed = line.trim_start_matches("acc = ");
            let (expr, cond) = match trimmed.split_once(" if ") {
                Some((e, c)) => (e, Some(c)),
                None => (trimmed, None),
            };
            let condition = cond.map(parse_condition);
            let (sign, value) = parse_expression(expr);
            (sign, value, condition)
        })
        .collect()
}

fn run(steps: impl IntoIterator<Item = Step>, init: isize) -> isize {
    steps.into_iter().fold(init, |acc, (sign, val, cond)| {
        let condition = cond.is_none_or(|(rhs, ord)| acc.cmp(&rhs) == ord);
        if condition { sign * acc + val } else { acc }
    })
}

#[test]
fn example_one() {
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
        .to_string();
    assert_eq!(run(input_into_steps(&input), 2026), 3545)
}

#[test]
fn example_two() {
    let steps = input_into_steps(
        &"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
            .to_string(),
    );

    let inputs = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];
    for input in inputs {
        assert_eq!(run(steps.clone(), input), 2026);
    }
    let ranges = compute_ranges(steps);
    let items = ranges
        .iter()
        .find(|r| (r.lo..=r.hi).contains(&2026))
        .map_or(0, |r| r.count);
    assert_eq!(items as usize, inputs.len());
}
