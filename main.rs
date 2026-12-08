use std::env;
use std::error::Error;

mod y2026;

const DEFAULT_PATH: &str = "test_input.txt";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let day: &str = args.get(2).ok_or("day must be included")?;

    let path: &str = if args.len() >= 4 {
        &args[3]
    } else {
        DEFAULT_PATH
    };

    match day {
        "1" => {
            let (p1, p2) = y2026::day01::run(path)?;
            println!("PartOne: {p1}\nPartTwo: {p2}");
        }

        "2" => {
            let (p1, p2) = y2026::day02::run(path)?;
            println!("PartOne: {p1}\nPartTwo: {p2}");
        }

        "3" => {
            let (p1, p2) = y2026::day03::run(path)?;
            println!("PartOne: {p1}\nPartTwo: {p2}");
        }

        "4" => {
            let (p1, p2) = y2026::day04::run(path)?;
            println!("PartOne: {p1}\nPartTwo: {p2}");
        }

        "5" => {
            let (p1, p2) = y2026::day05::run(path)?;
            println!("PartOne: {p1}\nPartTwo: {p2}");
        }

        _ => eprintln!("unknown day: {day}"),
    }

    Ok(())
}
