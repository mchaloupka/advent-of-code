#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    T,
    E,
}

pub fn run(input: &str) {
    let map: Vec<Vec<_>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Place::T,
                    '.' => Place::E,
                    _ => panic!("Invalid entry"),
                })
                .collect()
        })
        .collect();

    let mut squares = 0;
    let mut squares_2 = 0;

    for y in 0..map.len() {
        for x in 0..map[y].len() {
            if map[y][x] == Place::T {
                for ty in y..map.len() {
                    for tx in x + 1..map[y].len() {
                        if map[ty][tx] == Place::T {
                            // We have point x,y and the next point on square tx,ty. Meaning we have vector (tx-x,ty-y).
                            // Ortogonal vector to that would be either (ty-y,x-tx) or (y-ty,tx-x)
                            // We want to ensure that after that it does not go up, so we select (ty-y,x-tx) as that satisfies it (ty >= y)

                            let dx1 = tx as i32 - x as i32;
                            let dy1 = ty as i32 - y as i32;
                            let dx2 = -dy1;
                            let dy2 = dx1;

                            let ty2 = (ty as i32) + dy2;
                            let tx2 = (tx as i32) + dx2;

                            if ty2 >= 0
                                && tx2 >= 0
                                && (ty2 as usize) < map.len()
                                && (tx2 as usize) < map[ty2 as usize].len()
                                && map[ty2 as usize][tx2 as usize] == Place::T
                            {
                                // We found even third point on the square as tree, let's get the fourth point
                                let ty3 = ty2 - dy1;
                                let tx3 = tx2 - dx1;

                                if ty3 >= 0
                                    && tx3 >= 0
                                    && (ty3 as usize) < map.len()
                                    && (tx3 as usize) < map[ty3 as usize].len()
                                    && map[ty3 as usize][tx3 as usize] == Place::T
                                {
                                    // No rotation case
                                    if dy1 == 0 {
                                        squares += 1;
                                    }

                                    squares_2 += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {}", squares);
    println!("Part 2: {}", squares_2);
}
