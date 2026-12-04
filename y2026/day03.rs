use std::collections::HashSet;
use std::error::Error;
use std::fs;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let input = fs::read_to_string(format!("y2026/day03/{path}"))?;

    Ok((part_one(&input), part_two(&input)))
}

fn part_one(input: &str) -> i64 {
    let lines = input.lines();
    let mut grid: Vec<Vec<char>> = Vec::new();

    for l in lines {
        grid.push(l.chars().collect());
    }

    let mut squares = 0;

    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            if grid[row][col] == '#' {
                let mut next_row = row + 1;
                let mut next_col = col + 1;
                while next_row < grid.len() && next_col < grid[0].len() {
                    if [
                        grid[next_row][col],
                        grid[next_row][next_col],
                        grid[row][next_col],
                    ]
                    .iter()
                    .all(|&f| f == '#')
                    {
                        squares += 1;
                    };
                    next_row += 1;
                    next_col += 1;
                }
            }
        }
    }
    squares
}

fn part_two(input: &str) -> i64 {
    let lines = input.lines();
    let mut grid: Vec<Vec<char>> = Vec::new();

    for l in lines {
        grid.push(l.chars().collect());
    }

    let mut squares = 0;

    let mut trees: Vec<(i64, i64)> = Vec::new();
    let mut tree_set: HashSet<(i64, i64)> = HashSet::new();

    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            if grid[row][col] == '#' {
                trees.push((row as i64, col as i64));
                tree_set.insert((row as i64, col as i64));
            }
        }
    }

    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let (x, y) = (trees[j].0 - trees[i].0, trees[j].1 - trees[i].1);

            // direction one
            let p1 = (trees[i].0 + y, trees[i].1 - x);
            let p2 = (trees[j].0 + y, trees[j].1 - x);
            if tree_set.contains(&p1) && tree_set.contains(&p2) {
                squares += 1
            }

            // direction two
            let p1 = (trees[i].0 - y, trees[i].1 + x);
            let p2 = (trees[j].0 - y, trees[j].1 + x);
            if tree_set.contains(&p1) && tree_set.contains(&p2) {
                squares += 1
            }
        }
    }
    squares / 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn part_one_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ]);

        for (input, expected) in cases {
            let one = part_one(input);
            assert_eq!(one, expected);
        }
    }

    #[test]
    fn part_two_test_input() {
        let cases: HashMap<&str, i64> = HashMap::from([
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ]);
        for (input, expected) in cases {
            let two = part_two(input);
            assert_eq!(two, expected);
        }
    }
}
