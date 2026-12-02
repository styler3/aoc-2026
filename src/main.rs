use clap::Parser;
use std::fs;

mod day01;
mod day02;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    day: u8,

    #[arg(short, long)]
    part: u8,

    #[arg(short, long, default_value_t = false)]
    example: bool,
}

fn main() {
    let args = Args::parse();
    let day = args.day;
    let part = args.part;
    let example = args.example;

    let filename = if example {
        format!("./inputs/day{:02}.example.txt", day)
    } else {
        format!("./inputs/day{:02}.txt", day)
    };

    let puzzle_input = fs::read_to_string(&filename).expect("Input file must be present");

    match day {
        1 => day01::main(part, &puzzle_input),
        2 => day02::main(part, &puzzle_input),
        _ => panic!("Unimplemented day"),
    }
}
