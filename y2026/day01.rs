use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
    let input = fs::read_to_string(format!("y2026/day01/{path}"))?;

    Ok((part_one(&input)?, part_two(&input)?))
}

fn part_one(input: &str) -> Result<i64, std::num::ParseIntError> {
    let counts = build_counts(input)?;

    let res: i64 = top_k(counts.iter().map(|(&k, &v)| (v, k)), 3)
        .into_iter()
        .map(|(_, key)| key)
        .product();

    Ok(res)
}

fn part_two(input: &str) -> Result<i64, std::num::ParseIntError> {
    let counts = build_counts(input)?;
    let res = top_k(counts.iter().map(|(&k, &v)| Reverse((v, k))), 3)
        .iter()
        .map(|Reverse((_, key))| key)
        .product();

    Ok(res)
}

fn build_counts(input: &str) -> Result<HashMap<i64, i64>, std::num::ParseIntError> {
    let lines = input.lines();
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for i in lines {
        if i.is_empty() {
            continue;
        }
        let n: i64 = i.parse()?;
        *counts.entry(n).or_insert(0) += 1;
    }

    Ok(counts)
}

fn top_k<T: Ord>(items: impl Iterator<Item = T>, k: usize) -> Vec<T> {
    let mut pq = BinaryHeap::new();

    for it in items {
        pq.push(Reverse(it));
        if pq.len() > k {
            pq.pop();
        }
    }

    pq.into_iter().map(|r| r.0).collect()
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn part_one_test_input() {
        let (one, _) = run("test_input.txt").unwrap();

        assert_eq!(one, 186276);
    }

    #[test]
    fn part_two_test_input() {
        let (_, two) = run("test_input.txt").unwrap();

        assert_eq!(two, 193050);
    }
}
