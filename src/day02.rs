use std::collections::HashMap;
use std::iter;

fn position(c: &char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Not a valid instruction: {c}"),
    }
}

pub fn parse(input: &str) -> Vec<char> {
    input
        .chars()
        .filter(|&c| matches!(c, 'r' | 'o' | 'y' | 'g' | 'b' | 'v'))
        .collect()
}

pub fn part1(input: &[char]) {
    let mut total = 0;
    let mut current_position = 0;

    let positions: Vec<i32> = input.iter().map(position).collect();

    for next_position in positions {
        let change = next_position - current_position;
        let change = if change == 0 {
            6
        } else if change < 0 {
            change + 6
        } else {
            change
        };
        total = total + change;
        current_position = next_position;
    }

    println!("{total}")
}

pub fn rearrange(input: &[char]) -> Vec<char> {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for value in input {
        counts
            .entry(*value)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut ideal_order: Vec<char> = Vec::new();

    for instruction in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = match counts.get(&instruction) {
            None => 0,
            Some(&count) => count,
        };
        ideal_order.extend(iter::repeat(instruction).take(count));
    }

    ideal_order
}

pub fn part2(input: &[char]) {
    let ideal_order = rearrange(input);
    part1(&ideal_order);
}

pub fn main(part: u8, puzzle_input: &str) {
    let input = parse(puzzle_input);

    match part {
        1 => part1(&input),
        2 => part2(&input),
        _ => panic!("Unimplemented part"),
    }
}
