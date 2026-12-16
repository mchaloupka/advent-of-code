use git2::Config as gitConfig;
use reqwest::blocking::Client;
use reqwest::header::{COOKIE, USER_AGENT};
use std::env;
use std::fs;
use std::io::Read;
use std::io::{BufReader, Write};
use std::time::Instant;

include!(concat!(env!("OUT_DIR"), "/days.rs"));

fn day_func(day: i32) -> fn(&str) {
    DAYS.iter()
        .find(|(d, _)| *d == day)
        .map(|(_, f)| *f)
        .unwrap_or_else(|| panic!("Day {day} is not implemented (no src/day{day:02}.rs)."))
}

fn input_file_path(day: i32) -> String {
    format!("./input/day{:02}.txt", day)
}

fn run_day(day: i32) {
    let path = input_file_path(day);
    let input = fs::read_to_string(&path).unwrap();

    let start_time = Instant::now();
    day_func(day)(&input);
    println!(
        "Time: {:.3}",
        (start_time.elapsed().as_millis() as f64) / 1000.0
    );
}

const DAY_TEMPLATE: &str = r#"pub fn run(input: &str) {
    let _ = input;

    println!("Part 1: TODO");
    println!("Part 2: TODO");
}
"#;

fn create_source_file(day: i32) {
    let path = format!("./src/day{:02}.rs", day);
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => {
            file.write_all(DAY_TEMPLATE.as_bytes())
                .expect("Failed to write source file template");
            println!("Created source file '{}'", path);
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            println!(
                "Source file '{}' already exists, leaving it untouched",
                path
            );
        }
        Err(e) => panic!("Failed to create source file '{}': {}", path, e),
    }
}

fn init_day(day: i32) {
    create_source_file(day);

    let url = format!("https://adventofcode.com/2026/day/{day}/input");

    let session = fs::read_to_string(".session")
        .expect("Was not able to load the 'session' cookie from .session file. Sign in to AOC pages, get the 'session' cookie and store it in .session file.");

    let name = gitConfig::open_default()
        .expect("Failed to get git config")
        .get_string("user.name")
        .expect("Failed to get 'user.name' from git config");

    let client = Client::new();

    let response = client
        .get(url)
        .header(USER_AGENT, name)
        .header(COOKIE, format!("session={}", session.trim()))
        .send()
        .unwrap();

    if !response.status().is_success() {
        panic!("Failed file download, most likely not authorized.");
    }

    let file_path = input_file_path(day);
    let mut file = fs::File::create(file_path.clone()).expect("Failed to create file for input.");

    let mut reader = BufReader::new(response);
    let mut buffer = Vec::new();
    reader
        .read_to_end(&mut buffer)
        .expect("Failed to read input from web");
    file.write_all(&buffer)
        .expect("Failed to write to output file");

    println!("Succeeded to write to file '{}'", file_path);
}

fn write_usage() {
    println!("Incorrect arguments, either day number to run code, or init followed by the day number to download input and create source file.");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => {
            if args[1] == "all" {
                for &(day, _) in DAYS {
                    println!("Day {}:", day);
                    run_day(day);
                }
            } else {
                run_day(args[1].parse().unwrap());
            }
        }
        3 => {
            if args[1] != "init" {
                write_usage();
            } else {
                init_day(args[2].parse().unwrap());
            }
        }
        _ => {
            write_usage();
        }
    }
}
