use std::collections::HashMap;

pub fn run(input: &str) {
    let mut numbers_freq: HashMap<usize, usize> = HashMap::new();

    input.lines().for_each(|line| {
        let number = line.parse().unwrap();
        *numbers_freq.entry(number).or_insert(0) += 1;
    });

    let mut entries: Vec<_> = numbers_freq.iter().collect();
    entries.sort_by_key(|k| k.1);
    let first_3: usize = entries.iter().rev().take(3).map(|k| k.0).product();
    let last_3: usize = entries.iter().take(3).map(|k| k.0).product();
    
    println!("Part 1: {}", first_3);
    println!("Part 2: {}", last_3);
}
