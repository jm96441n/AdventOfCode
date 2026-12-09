use std::collections::HashSet;
use std::collections::VecDeque;
use std::error::Error;
use std::fmt::Debug;
use std::fs;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let input = fs::read_to_string(format!("y2026/day05/{path}"))?;

    Ok((part_one(&input), part_two(&input)))
}

trait Button: Debug {
    fn apply(&self, val: i64) -> i64;
}

#[derive(Debug)]
struct Type {
    value: i64,
}

impl Button for Type {
    fn apply(&self, val: i64) -> i64 {
        val * 10 + self.value
    }
}

#[derive(Debug)]
struct Multiply {
    value: i64,
}

impl Button for Multiply {
    fn apply(&self, val: i64) -> i64 {
        val * self.value
    }
}

#[derive(Debug)]
struct Divide {
    value: i64,
}

impl Button for Divide {
    fn apply(&self, val: i64) -> i64 {
        val / self.value
    }
}

#[derive(Debug)]
struct Replace {
    old: i64,
    new: i64,
}

impl Button for Replace {
    fn apply(&self, val: i64) -> i64 {
        let mut n: i64 = val;
        let mut place: i64 = 1;
        let mut out = 0;
        while n > 0 {
            let mut d: i64 = n % 10;
            if d == self.old {
                d = self.new;
            }
            out += d * place;
            place *= 10;
            n = n / 10;
        }

        out
    }
}

#[derive(Debug)]
struct Octal {}

impl Button for Octal {
    fn apply(&self, val: i64) -> i64 {
        let mut out = 0;
        let mut pow = 0;

        let mut n: i64 = val;
        let base: i64 = 10;
        while n > 0 {
            let d = n % 8;
            out += d * base.pow(pow);
            pow += 1;
            n = n / 8;
        }

        out
    }
}

#[derive(Debug)]
struct Bksp {}

impl Button for Bksp {
    fn apply(&self, val: i64) -> i64 {
        val / 10
    }
}

fn part_one(input: &str) -> i64 {
    let btns = parse_input(input);

    let mut nums: HashSet<i64> = HashSet::new();
    backtrack(&btns, 0, 0, &mut nums);
    nums.iter().sum()
}

fn backtrack(vals: &[Box<dyn Button>], val: i64, depth: usize, nums: &mut HashSet<i64>) {
    if depth == 3 {
        nums.insert(val);
        return;
    }

    for btn in vals {
        backtrack(vals, btn.apply(val), depth + 1, nums);
    }
}

fn part_two(input: &str) -> i64 {
    println!("starting loop");
    let mut seen_nums: HashSet<i64> = HashSet::new();
    let mut q: VecDeque<i64> = VecDeque::new();
    let btns = parse_input(input);

    q.push_back(0);

    seen_nums.insert(0);
    while let Some(cur_display) = q.pop_front() {
        for btn in &btns {
            let next_val = btn.apply(cur_display);
            if next_val >= 10_000 {
                continue;
            }
            if seen_nums.insert(next_val) {
                q.push_back(next_val);
            }
        }
    }

    seen_nums.iter().sum()
}

fn trim_parens(mut s: &str) -> &str {
    s = s.trim_suffix("\n");
    s = s.trim_prefix("[");
    s = s.trim_suffix("]");
    s
}

fn parse_input(input: &str) -> Vec<Box<dyn Button>> {
    let vals = input.split(" ").map(trim_parens);

    let mut btns: Vec<Box<dyn Button>> = Vec::new();
    for v in vals {
        match v {
            x if x.contains("->") => {
                let split: Vec<&str> = x.split("->").collect();
                btns.push(Box::new(Replace {
                    old: split[0].parse().unwrap(),
                    new: split[1].parse().unwrap(),
                }));
            }
            x if x.bytes().all(|b| b.is_ascii_digit()) => btns.push(Box::new(Type {
                value: x.parse().unwrap(),
            })),
            x if x.starts_with("*") => {
                btns.push(Box::new(Multiply {
                    value: x.trim_prefix("*").parse().unwrap(),
                }));
            }
            x if x.starts_with("/") => {
                btns.push(Box::new(Divide {
                    value: x.trim_prefix("/").parse().unwrap(),
                }));
            }
            "oct" => btns.push(Box::new(Octal {})),
            "bksp" => btns.push(Box::new(Bksp {})),
            _ => eprint!("oh no"),
        }
    }
    btns
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn part_one_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([
            ("[9] [9] [9]", 999),
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268),
        ]);
        for (input, expected) in cases {
            let one = part_one(input);
            assert_eq!(
                one, expected,
                "Expected {expected}, got {one} for input: {input}"
            );
        }
    }

    #[test]
    fn part_two_test_input() {
        let cases: HashMap<&str, i64> =
            HashMap::from([("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]);
        for (input, expected) in cases {
            let two = part_two(input);
            assert_eq!(two, expected);
        }
    }
}
