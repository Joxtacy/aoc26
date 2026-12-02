use std::{fs, process::exit};

use clap::{Parser, command};

#[derive(Debug, Parser)]
#[command(version, about = "Creates a new Advent of Code day with template files. Run this from the root of your AoC workspace directory.", long_about = None)]
struct Cli {
    /// Name of the Advent of Code day binary
    name: String,
}

fn main() {
    let cli = Cli::parse();

    let binary_name = cli.name.clone();
    let binding = r#"use utils::parse_lines;

const INPUT: &str = include_str!("../../inputs/binary_name.txt");

///
/// Answer =
///
fn part1(input: &str) -> i32 {
    let lines = parse_lines(input);
    0
}

///
/// Answer =
///
fn part2(input: &str) -> u64 {
    let lines = parse_lines(input);
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
"#
    .replace("binary_name", &binary_name);
    let binary = binding.trim_start();

    let binding = r#"[package]
name = "binary_name"
version = "0.1.0"
edition = "2024"

[dependencies]
utils = { path = "../utils" }
itertools = { workspace = true }
"#
    .replace("binary_name", cli.name.as_str());
    let cargo = binding.trim_start();

    let res = fs::exists(format!("./{}", cli.name.as_str()));
    match res {
        Ok(exists) if exists => {
            eprintln!("{} already exists", cli.name.as_str());
            exit(1);
        }
        _ => {}
    }

    fs::create_dir_all(format!("./{}/src", cli.name.as_str()))
        .expect("Should be able to create new directory");
    fs::write(format!("./{}/src/main.rs", cli.name.as_str()), binary)
        .expect("Should be able to create src/main.rs");
    fs::write(format!("./{}/Cargo.toml", cli.name.as_str()), cargo)
        .expect("Should be able to create Cargo.toml");
    fs::write(format!("./inputs/{}.txt", cli.name.as_str()), "")
        .expect("Should be able to create new input file");
}
