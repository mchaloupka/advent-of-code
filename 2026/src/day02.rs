use std::collections::HashMap;

#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

fn distance(from: Color, to: Color) -> usize {
    let distance_to_next = (to as usize) + 6 - (from as usize);

    if distance_to_next > 6 {
        distance_to_next - 6
    } else {
        distance_to_next
    }
}

pub fn run(input: &str) {
    let instructions: Vec<_> = input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            _ => panic!("Invalid entry"),
        })
        .collect();

    let mut dist = 0;
    let mut cur_color = Color::R;
    let mut instr_freq: HashMap<Color, usize> = HashMap::new();

    for instr in instructions {
        dist += distance(cur_color, instr);
        cur_color = instr;
        *instr_freq.entry(instr).or_insert(0) += 1;
    }

    let mut dist_part_2 = 0;
    instr_freq.iter().for_each(|k| dist_part_2 += 6 * (k.1 - 1));

    let mut colours: Vec<_> = instr_freq
        .keys()
        .map(|k| if *k == Color::R { 6 } else { *k as usize })
        .collect();
    colours.sort_by_key(|k| 6 - k);
    let mut cur_pos = 6;
    for pos in colours {
        dist_part_2 += (6 - cur_pos) + pos;
        cur_pos = pos;
    }

    println!("Part 1: {}", dist);
    println!("Part 2: {}", dist_part_2)
}
