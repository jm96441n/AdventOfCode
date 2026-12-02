use std::error::Error;
use std::fs;

fn idx(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

const LEN: i64 = 6;

pub fn run(input_file: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let input = fs::read_to_string(format!("y2026/day02/{input_file}"))?;
    let input = input.trim_end();
    Ok((part_one(input), part_two(input)))
}

fn part_one(input: &str) -> i64 {
    let mut cur_char = 'r';
    let mut dist = 0;
    for c in input.chars() {
        let cur_char_idx = idx(cur_char);
        let next_char_idx = idx(c);

        dist += get_dist(cur_char_idx, next_char_idx);

        cur_char = c;
    }
    dist
}

fn get_dist(cur_char_idx: i64, next_char_idx: i64) -> i64 {
    if cur_char_idx < next_char_idx {
        next_char_idx - cur_char_idx
    } else {
        LEN - cur_char_idx + next_char_idx
    }
}

fn part_two(input: &str) -> i64 {
    let mut counts = [0u32; 6]; // fill an array of size 6 with "0" as a u32
    for c in input.chars() {
        counts[idx(c) as usize] += 1; // increment count of the number of those
    }

    let mut cur = 0i64; // this is a 0 of i64, so representing  the color index of 'r'
    let mut dist = 0i64; // initialize the distance to be 0

    loop {
        // this gets the idx of the next letter, we go over all the indices
        // and filter out letters with a count of 0 and then find the max distance based on
        // remaining letters
        // Some(next) will set a value to `next` if the filter/max returns something, otherwise we
        // fall into the break
        let Some(next) = (0..LEN)
            .filter(|&i| counts[i as usize] > 0)
            .max_by_key(|&i| get_dist(cur, i))
        else {
            break;
        };

        dist += get_dist(cur, next);
        counts[next as usize] -= 1;
        cur = next;
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_part_one() {
        let inputs: HashMap<&str, i64> =
            HashMap::from([("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]);

        for (input, expected) in inputs {
            let one = part_one(input);
            assert_eq!(one, expected, "input: {input}")
        }
    }

    #[test]
    fn test_part_two() {
        let inputs: HashMap<&str, i64> = HashMap::from([
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]);

        for (input, expected) in inputs {
            let two = part_two(input);
            assert_eq!(two, expected, "input: {input}")
        }
    }
}
