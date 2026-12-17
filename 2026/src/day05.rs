use std::collections::HashSet;
use cached::macros::cached;

#[derive(Debug)]
enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Rep(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn apply(self: &Button, input: usize) -> usize {
        let next = match self {
            Button::Num(x) => input * 10 + x,
            Button::Mul(x) => input * x,
            Button::Div(x) => input / x,
            Button::Rep(f, t) => input.to_string().replace(&f.to_string(), &t.to_string()).parse().unwrap(),
            Button::Oct => format!("{input:o}").parse().unwrap(),
            Button::Bksp => input / 10,
        };

        if next > 9999 {
            input
        } else {
            next
        }
    }

    fn parse(button_str: &str) -> Button {
        if button_str == "[oct]" {
            Button::Oct
        } else if button_str == "[bksp]" {
            Button::Bksp
        } else if button_str.starts_with("[*") {
            Button::Mul(button_str[2..button_str.len() -1].parse().unwrap())
        } else if button_str.starts_with("[/") {
            Button::Div(button_str[2..button_str.len() -1].parse().unwrap())
        } else if button_str.contains("->") {
            let (lp, rp) = button_str[1..button_str.len() - 1].split_once("->").unwrap();
            Button::Rep(lp.parse().unwrap(), rp.parse().unwrap())
        } else {
            Button::Num(button_str[1..button_str.len() - 1].parse().unwrap())
        }
    }
}

#[cached]
fn reaches_in_presses(input: usize, presses: usize, #[cached_skip] buttons: &Vec<Button>) -> HashSet<usize> {
    let mut output = HashSet::new();
    
    if presses == 0 {
        output.insert(input);
    } else {
        for button in buttons {
            let next_input = button.apply(input);

            for next_number in reaches_in_presses(next_input, presses - 1, buttons) {
                output.insert(next_number);
            }
        }
    }

    output
}

pub fn run(input: &str) {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(Button::parse)
        .collect();

    let part_1: usize = reaches_in_presses(0, 3, &buttons).iter().sum();

    println!("Part 1: {}", part_1);

    let mut changed = true;
    let mut presses = 1;
    let mut previous = HashSet::new();

    while changed {
        let this = reaches_in_presses(0, presses, &buttons);

        println!("Presses {}: {}", presses, this.len());

        if this.is_subset(&previous) {
            changed = false;
        } else {
            previous = this;
            presses += 1;
        }
    }

    let part_2: usize = previous.iter().sum();

    println!("Part 2: {}", part_2);
}
