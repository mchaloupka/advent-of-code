use core::fmt;
use std::collections::{HashMap, HashSet};

type Vector = (i32, i32);

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    At(Vector),
    Offset(&'a str, Vector),
    Between(&'a str, &'a str),
    Extend(&'a str, &'a str),
}

impl<'a> fmt::Display for Instruction<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::At((x, y)) => write!(f, "At({},{})", x, y),
            Instruction::Offset(from, (x, y)) => write!(f, "Offset({},({},{}))", from, x, y),
            Instruction::Between(p1, p2) => write!(f, "Between({},{})", p1, p2),
            Instruction::Extend(mid, other) => write!(f, "Extend({},{})", mid, other),
        }
    }
}

fn parse_vector(input: &str) -> Vector {
    let (left, right) = input.split_once(",").unwrap();
    (left.parse().unwrap(), right.parse().unwrap())
}

fn parse_instructions<'a>(input: &'a str) -> HashMap<&'a str, Vec<Instruction<'a>>> {
    let mut output: HashMap<&'a str, Vec<Instruction<'a>>> = HashMap::new();

    for line in input.lines() {
        let parts: Vec<_> = line.split_whitespace().collect();
        let from = parts[0];

        let entry = output.entry(from).or_default();
        
        if parts[2] == "at" {
            entry.push(Instruction::At(parse_vector(parts[3])));
        } else if parts[2] == "between" {
            let (mid, p1, p2) = (from, parts[3], parts[5]);
            entry.push(Instruction::Between(p1, p2));
            output.entry(p1).or_default().push(Instruction::Extend(mid, p2));
            output.entry(p2).or_default().push(Instruction::Extend(mid, p1));
        } else if parts[3] == "from" {
            let (ox, oy) = parse_vector(parts[2]);
            let to = parts[4];
            entry.push(Instruction::Offset(to, (ox, oy)));
            output.entry(to).or_default().push(Instruction::Offset(from, (-ox, -oy))); 
        } else {
            panic!("Unknown input");
        }
    }

    output
}

/// All `(mid, p1, p2)` triples from `Between` instructions.
fn collect_betweens<'a>(
    instructions: &HashMap<&'a str, Vec<Instruction<'a>>>,
) -> Vec<(&'a str, &'a str, &'a str)> {
    let mut betweens = Vec::new();

    for (&mid, mid_instructions) in instructions.iter() {
        for instruction in mid_instructions.iter() {
            if let Instruction::Between(p1, p2) = *instruction {
                betweens.push((mid, p1, p2));
            }
        }
    }

    betweens
}

/// Returns `d` such that `to = from + d`, if known by a single offset step.
fn step_offset(instructions: &HashMap<&str, Vec<Instruction>>, from: &str, to: &str) -> Option<Vector> {
    if from == to {
        return Some((0, 0));
    }
    instructions.get(from)?.iter().find_map(|i| match *i {
        Instruction::Offset(other, (dx, dy)) if other == to => Some((-dx, -dy)),
        _ => None,
    })
}

/// New offsets `(p, q, d)` meaning `p = q + d`, derived from pairs of betweens:
/// - shifted segment: ends of M2 are ends of M1 moved by d1, d2  =>  M2 = M1 + (d1+d2)/2
/// - shared midpoint: M2 = M1 + dm, X2 = X1 + dx                  =>  Y2 = Y1 + 2*dm - dx
fn find_new_offsets<'a>(
    instructions: &HashMap<&'a str, Vec<Instruction<'a>>>,
    betweens: &[(&'a str, &'a str, &'a str)],
) -> Vec<(&'a str, &'a str, Vector)> {
    let mut found = Vec::new();

    for (i, &(m1, a1, b1)) in betweens.iter().enumerate() {
        for &(m2, a2, b2) in betweens[i + 1..].iter() {
            match step_offset(instructions, m1, m2) {
                None => {
                    for (c, d) in [(a2, b2), (b2, a2)] {
                        if let (Some(d1), Some(d2)) =
                            (step_offset(instructions, a1, c), step_offset(instructions, b1, d))
                        {
                            found.push((m2, m1, half((d1.0 + d2.0, d1.1 + d2.1))));
                            break;
                        }
                    }
                }
                Some(dm) => {
                    for (x1, y1) in [(a1, b1), (b1, a1)] {
                        for (x2, y2) in [(a2, b2), (b2, a2)] {
                            if let Some(dx) = step_offset(instructions, x1, x2) {
                                if step_offset(instructions, y1, y2).is_none() {
                                    found.push((y2, y1, (2 * dm.0 - dx.0, 2 * dm.1 - dx.1)));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    found
}

fn half((x, y): Vector) -> Vector {
    assert!(x % 2 == 0 && y % 2 == 0, "non-integer offset");
    (x / 2, y / 2)
}

pub fn run(input: &str) {
    let mut instructions = parse_instructions(input);
    let betweens = collect_betweens(&instructions);

    let mut locations = HashMap::new();
    let mut missing_locations: HashSet<&str> = HashSet::from_iter(instructions.keys().copied());

    while !missing_locations.is_empty() {
        let to_process = missing_locations.clone();

        for &missing_location in to_process.iter() {
            for &instruction in instructions[missing_location].iter() {
                let location = match instruction {
                    Instruction::At(x) => Option::Some(x),
                    Instruction::Offset(from, (dx, dy)) => {
                        locations.get(from).map(|(px,py)| (px + dx, py + dy))
                    },
                    Instruction::Between(p1, p2) => {
                        let p1loc = locations.get(p1);
                        let p2loc = locations.get(p2);

                        match (p1loc, p2loc) {
                            (Some((p1x, p1y)), Some((p2x, p2y))) => Option::Some(((p1x+p2x) / 2, (p1y + p2y) / 2)),
                            _ => Option::None
                        }
                    },
                    Instruction::Extend(mid, other) => {
                        match (locations.get(mid), locations.get(other)) {
                            (Some((mx, my)), Some((ox, oy))) => Option::Some((2 * mx - ox, 2 * my - oy)),
                            _ => Option::None
                        }
                    },
                };

                if let Some(x) = location {
                    locations.insert(missing_location, x);
                    missing_locations.remove(missing_location);
                    break;
                }
            }
        }

        if missing_locations.len() == to_process.len() {
            // Nothing was processed, derive new offsets from pairs of betweens
            let mut added = false;
            for (p, q, (dx, dy)) in find_new_offsets(&instructions, &betweens) {
                if step_offset(&instructions, q, p).is_none() {
                    instructions.entry(p).or_default().push(Instruction::Offset(q, (dx, dy)));
                    instructions.entry(q).or_default().push(Instruction::Offset(p, (-dx, -dy)));
                    added = true;
                }
            }
            if added {
                continue;
            } else {
                break;
            }
        }
    }

    let (sx, sy) = locations["SHOVEL"];
    let (xx, xy) = locations["X"];

    println!("Part 1: {},{}", sx, sy);
    println!("Part 2: {},{}", xx, xy);
}
