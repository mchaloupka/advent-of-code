use cached::proc_macro::cached;

#[cached]
fn find_block(offset: usize) -> (usize, usize) {
    let step = (8 * offset + 1).isqrt().div_ceil(2);
    let block_start = (step - 1) * step / 2;
    (step, offset - block_start)
}

fn get_character(mut pos: usize, seed: &[u8]) -> u8 {
    let seed_len = seed.len();
    while pos >= seed_len {
        let (step, offset_in_block) = find_block(pos - seed_len);
        let last_copied_index = 2 * step - 2;
        pos = last_copied_index - offset_in_block;
    }
    seed[pos]
}

fn password(seed: &str, start: usize, length: usize) -> String {
    // `start` is 1-indexed in the puzzle
    (start - 1..start - 1 + length)
        .map(|p| get_character(p, seed.as_bytes()) as char)
        .collect()
}

pub fn run(input: &str) {
    let lines: Vec<_> = input.lines().map(|l| l.split_once(": ").unwrap()).collect();
    let seed: &str = lines[0].1;
    let start: usize = lines[1].1.parse().unwrap();
    let length: usize = lines[2].1.parse().unwrap();

    println!("Part 1: {}", password(seed, start, length));
    println!("Part 2: {}", password(seed, start + 100_000_000_000_000, length));
}