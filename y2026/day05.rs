use std::collections::HashSet;
use std::error::Error;
use std::fs;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let input = fs::read_to_string(format!("y2026/day05/{path}"))?;

    Ok((part_one(&input), part_two(&input)))
}

fn part_one(input: &str) -> i64 {
    let vals = parse_input(input);
    fn backtrack<'a>(
        vals: &[&'a str],
        idx: usize,
        cur_path: &mut Vec<&'a str>,
        nums: &mut HashSet<i64>,
    ) {
        if cur_path.len() == 3 {
            let mut res = String::new();
            for op in cur_path {
                match *op {
                    x if x.contains("->") => {
                        let split: Vec<&str> = x.split("->").collect();
                        res = res.replace(split[0], split[1]);
                    }
                    x if x.bytes().all(|b| b.is_ascii_digit()) => {
                        res.push_str(op);
                    }
                    x if x.starts_with("*") => {
                        let n: i64 = x.trim_prefix("*").parse().unwrap();
                        let r: i64 = res.parse::<i64>().unwrap() * n;
                        res = format!("{r}");
                    }
                    x if x.starts_with("/") => {
                        let n: i64 = x.trim_prefix("*").parse().unwrap();
                        let r: i64 = res.parse::<i64>().unwrap() / n;
                        res = format!("{r}");
                    }
                    "oct" => {
                        let n: i64 = res.parse().unwrap();
                        res = format!("{:o}", n)
                    }
                    "bksp" => {
                        res.pop();
                    }
                    _ => eprint!("oh no"),
                }
            }
            nums.insert(res.parse().unwrap());
            return;
        }

        for i in idx..vals.len() {
            cur_path.push(vals[i]);
            backtrack(vals, i + 1, cur_path, nums);
            cur_path.pop();
        }
    }

    let mut nums: HashSet<i64> = HashSet::new();
    backtrack(&vals, 0, &mut Vec::new(), &mut nums);
    nums.iter().sum()
}

fn part_two(_input: &str) -> i64 {
    0
}

fn trim_parens(mut s: &str) -> &str {
    s = s.trim_prefix("[");
    s = s.trim_suffix("]");
    s
}

fn parse_input(input: &str) -> Vec<&str> {
    input.split(" ").map(trim_parens).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn part_one_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([
            ("[9] [9] [9]", 999),
            ("[9] [9] [9->8]", 88),
            ("[9] [9] [9] [9->8]", 1087),
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 4628),
        ]);
        for (input, expected) in cases {
            let one = part_one(input);
            assert_eq!(one, expected);
        }
    }

    #[test]
    fn part_two_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([]);
        for (input, expected) in cases {
            let two = part_two(input);
            assert_eq!(two, expected);
        }
    }
}
