use std::cmp::Reverse;
use std::collections::HashMap;

fn parse(input: &str) -> Vec<u32> {
    input
        .split_terminator("\n")
        .map(|number_string| number_string.parse::<u32>().unwrap())
        .collect()
}

fn part1(input: &[u32]) {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for value in input {
        counts
            .entry(*value)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut pairs: Vec<(u32, u32)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| Reverse(count));

    let result: u32 = pairs
        .iter()
        .take(3)
        .fold(1, |total, &(value, _count)| total * value);

    println!("{result}");
}

fn part2(input: &[u32]) {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for value in input {
        counts
            .entry(*value)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut pairs: Vec<(u32, u32)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| count);

    let result: u32 = pairs
        .iter()
        .take(3)
        .fold(1, |total, &(value, _count)| total * value);

    println!("{result}");
}

pub fn main(part: u8, puzzle_input: &str) {
    let input = parse(puzzle_input);

    match part {
        1 => part1(&input),
        2 => part2(&input),
        _ => panic!("Unimplemented part"),
    }
}
