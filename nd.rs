use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let unpadded_day = args.get(1).ok_or("day must be included")?;
    let day_num: u8 = unpadded_day.parse().map_err(|_| "day must be a number")?;
    let day = format!("{day_num:02}");
    day.parse::<u8>()?;

    let dir = format!("y2026/day{day}");
    // if the path already exists return out
    if Path::exists(Path::new(&dir)) {
        return Ok(());
    }

    generate_input_files(&dir)?;
    generate_challenge_file(&day)?;
    update_mod_file(&day)?;
    update_main_file(&day, &unpadded_day)?;

    Ok(())
}

fn generate_input_files(dir: &str) -> Result<(), Box<dyn Error>> {
    // create the dir for the input files
    fs::create_dir(dir)?;

    for f in [format!("{dir}/input.txt"), format!("{dir}/test_input.txt")] {
        fs::File::create(f)?;
    }

    Ok(())
}

fn generate_challenge_file(day: &str) -> Result<(), Box<dyn Error>> {
    let content = format!(
        r#"use std::fs;
use std::error::Error;

pub fn run(path: &str) -> Result<(i64, i64), Box<dyn Error>> {{
    let input = fs::read_to_string(format!("y2026/day{day}/{{path}}"))?;

    Ok((part_one(&input), part_two(&input)))
}}

fn part_one(input: &str) -> i64 {{
    0
}}

fn part_two(input: &str) -> i64 {{
    0
}}


#[cfg(test)]
mod tests {{
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn part_one_test_input() {{
        let cases: HashMap<&str, i64> = HashMap::from([]);
        for (input, expected) in cases {{
            let one = part_one(input);
            assert_eq!(one, expected);
        }}
    }}

    #[test]
    fn part_two_test_input() {{
        let cases: HashMap<&str, i64> = HashMap::from([]);
        for (input, expected) in cases {{
            let two = part_two(input);
            assert_eq!(two, expected);
        }}
    }}
}}
"#
    );

    let mut f = File::create(format!("y2026/day{day}.rs"))?;

    f.write_all(content.as_bytes())?;

    Ok(())
}

fn update_mod_file(day: &str) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("y2026/mod.rs")?;

    fs::write("y2026/mod.rs", format!("{contents}pub mod day{day};\n"))?;
    Ok(())
}

fn update_main_file(day: &str, unpadded_day: &str) -> Result<(), Box<dyn Error>> {
    let mut contents = fs::read_to_string("main.rs")?;

    let branch = format!(
        "        \"{unpadded_day}\" => {{\n            let (p1, p2) = y2026::day{day}::run(path)?;\n            println!(\"PartOne: {{p1}}\\nPartTwo: {{p2}}\");\n        }}\n\n"
    );

    contents = contents.replacen(
        "        _ => eprintln!",
        &format!("{branch}        _ => eprintln!"),
        1,
    );

    fs::write("main.rs", contents)?;

    Ok(())
}
