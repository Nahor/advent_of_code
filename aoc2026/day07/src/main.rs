use anyhow::Result;
use clap::{Parser, Subcommand};
use common::read_input_u8;
use day07::*;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
// snake case to match the name of module and thus have the same name between `cargo run` and `cargo test`
#[command(rename_all = "snake_case")]
enum Command {
    /// Part 1
    Part1 { file: Option<PathBuf> },

    /// Part 2
    Part2 { file: Option<PathBuf> },

    /// Part 2 good_lp
    Part2GoodLp { file: Option<PathBuf> },

    /// Part 2 gaussian
    Part2Gaussian { file: Option<PathBuf> },
}

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Some(Command::Part1 { file }) => {
            let (filename, content) = read_input_u8!(file)?;
            println!("Result: {}", part1::run(filename, &content)?)
        }
        Some(Command::Part2 { file }) => {
            let (filename, content) = read_input_u8!(file)?;
            println!("Result: {}", part2::run(filename, &content)?)
        }
        Some(Command::Part2GoodLp { file }) => {
            let (filename, content) = read_input_u8!(file)?;
            println!("Result: {}", part2_goodlp::run(filename, &content)?)
        }
        Some(Command::Part2Gaussian { file }) => {
            let (filename, content) = read_input_u8!(file)?;
            println!("Result: {}", part2_gaussian::run(filename, &content)?)
        }
        None => {
            let (filename, content) = read_input_u8!(None)?;
            println!("Result: {}", part1::run(filename, &content)?)
        }
    }

    Ok(())
}
