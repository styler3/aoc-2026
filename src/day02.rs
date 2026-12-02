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

pub fn main(part: u8, puzzle_input: &str) {
    let input = parse(puzzle_input);

    match part {
        1 => part1(&input),
        _ => panic!("Unimplemented part"),
    }
}
