use std::cmp::min;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

impl Color {
    fn parse(c: char) -> Color {
        match c {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            '?' => Color::Unknown,
            _ => panic!("Invalid entry"),
        }
    }
}

fn valid_instructions(instructions: &[Color], input: &[Color]) -> bool {
    let mut updated_instructions: Vec<_> = instructions.to_vec();
    
    for i in 0..min(updated_instructions.len(), input.len()) {
        if input[i] == Color::Unknown { continue; }
        else if updated_instructions[i] == Color::Unknown {
            updated_instructions[i] = input[i];
        } else if updated_instructions[i] != input[i] {
            return false;
        }
    }

    if input.len() > instructions.len() {
        valid_instructions(&updated_instructions, &input[updated_instructions.len()..])
    } else {
        true
    }
}

fn min_instruction_length(input: &[Color]) -> usize {
    for i in 1..=input.len() {
        let instructions: Vec<_> = input.iter().take(i).copied().collect();

        if valid_instructions(&instructions, &input[i..]) {
            return i
        }
    }

    panic!("Full length should always match");
}

pub fn run(input: &str) {
    let part_1: usize = input.lines().map(|line| {
        let barcode: Vec<_> = line.chars().map(Color::parse).collect();
        min_instruction_length(&barcode)
    }).sum();

    let part_2_input: Vec<_> = input.chars().filter(|c| !c.is_whitespace()).map(Color::parse).collect();
    let part_2 = min_instruction_length(&part_2_input);

    println!("Part 1: {}", part_1);
    println!("Part 2: {}", part_2);
}
