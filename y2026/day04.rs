use std::collections::VecDeque;
use std::error::Error;
use std::fs;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let input = fs::read_to_string(format!("y2026/day04/{path}"))?;

    Ok((part_one(&input), part_two(&input)))
}

fn part_one(input: &str) -> i64 {
    input.lines().map(find_shortest_len).sum()
    // below is my original code, found the above shorter
    // let codes = input.lines();
    // let mut total = 0;
    // for code in codes {
    // let shortest_len = find_shortest_len(code);
    // total += shortest_len;
    // }
    // total
}

fn find_shortest_len(code: &str) -> i64 {
    let mut candidate: String = String::new();
    for letter in code.chars() {
        candidate.push(letter);
        if pattern_matches(&candidate, code) {
            return candidate.len() as i64;
        }
    }
    0
}

fn pattern_matches(candidate: &str, code: &str) -> bool {
    // used a deque because didn't want to think about indexing math
    let mut q = VecDeque::new();
    for c in candidate.chars() {
        q.push_back(c);
    }

    for c in code.chars() {
        // unwrap because we know the queue will always have something in it
        let v = q.pop_front().unwrap();
        match v {
            '?' => q.push_back(c),
            _ => {
                if c == v || c == '?' {
                    q.push_back(v);
                } else {
                    return false;
                }
            }
        }
    }

    true
}

fn part_two(input: &str) -> i64 {
    let code = input.lines().collect::<String>();
    find_shortest_len(&code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn part_one_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
            16,
        )]);
        for (input, expected) in cases {
            let one = part_one(input);
            assert_eq!(one, expected);
        }
    }

    #[test]
    fn part_two_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
            16,
        )]);
        for (input, expected) in cases {
            let two = part_two(input);
            assert_eq!(two, expected);
        }
    }
}
