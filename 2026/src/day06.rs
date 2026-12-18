use std::collections::{HashMap, HashSet} ;

use cached::cached;

type Graph = HashMap<usize, Vec<usize>>;
type Coord = (i32, i32);

fn add_edge(from: usize, to: usize, graph: &mut Graph) {
    let entry = graph.entry(from).or_default();
    if !entry.contains(&to) {
        entry.push(to);
    }
}

fn parse_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.split_once("-").unwrap();
        let from: usize = left.parse().unwrap();

        right.split(",").map(|p| { p.parse().unwrap() }).for_each(|to| {
            add_edge(from, to, &mut graph);
            add_edge(to, from, &mut graph);
        });
    }

    graph
}

#[cached]
fn reachable_in_steps(from: usize, steps: usize, #[cached_skip] graph: &Graph) -> HashSet<usize> {
    let mut output = HashSet::new();
    
    output.insert(from);

    if steps > 0 {
        for neighbour in graph[&from].iter() {
            let from_neighbour = reachable_in_steps(*neighbour, steps - 1, graph);
            output.extend(from_neighbour);
        }
    }

    output
}

fn find_middle(graph: &Graph) -> usize {
    for in_steps in 0..=graph.keys().len() {
        for point in graph.keys() {
            let reachable =  reachable_in_steps(*point, in_steps, graph);

            if reachable.len() == graph.keys().len() {
                return *point;
            }
        }
    }

    panic!("Not found middle")
}

fn get_min_distance(from: usize, to: usize, graph: &Graph) -> usize {
    for in_steps in 0..=graph.keys().len() {
        let reachable =  reachable_in_steps(from, in_steps, graph);
        if reachable.contains(&to) {
            return in_steps;
        }
    }

    panic!("Not found distance")
}

fn get_coords_at_distance(point: Coord, distance: usize) -> HashSet<Coord> {
    let mut output = HashSet::new();
    let (px, py) = point;
    
    for dx in 0..=(distance as i32) {
        let dy = (distance as i32) - dx;

        output.insert((px + dx, py + dy));
        output.insert((px - dx, py + dy));
        output.insert((px + dx, py - dy));
        output.insert((px - dx, py - dy));
    }

    output
}

fn get_possible_coords(point: usize, known_points: &HashMap<usize, Coord>, graph: &Graph) -> Vec<Coord> {
    let mut output: Vec<_> = Vec::new();

    for (known_point, loc) in known_points {
        if output.len() == 1 {
            break;
        }

        let coord_candidates = get_coords_at_distance(*loc, get_min_distance(point, *known_point, graph));
        
        // When it is first attempt, we just take the coords otherwise we intersect
        if output.is_empty() {
            output = Vec::from_iter(coord_candidates);
        } else {
            output = output.iter().filter(|x| coord_candidates.contains(x)).copied().collect();
        }
    }

    output
}

pub fn run(input: &str) {
    let graph = parse_graph(input);

    println!("Part 1: {}", find_middle(&graph));

    let mut known_points = HashMap::new();
    known_points.insert(1, (47, 30));
    known_points.insert(2, (29, 59));
    known_points.insert(3, (56, 35));

    // Let's identify other known points based of distance
    for point in graph.keys() {
        let possible = get_possible_coords(*point, &known_points, &graph);
        if possible.len() == 1 {
            known_points.insert(*point, possible[0]);
        }
    }

    let candidates_2026 = get_possible_coords(2026, &known_points, &graph);

    if candidates_2026.len() != 1 {
        panic!("We need to keep searching")
    }

    let (px, py) = candidates_2026[0];

    println!("Part 2: {},{}", px, py);
}
