use std::collections::HashMap;

type Point = (f64, f64);

enum Command {
    Between(String, String),
    From(Point, String),
    At(Point),
}

impl Command {
    fn solve(&self, map: &HashMap<String, Command>) -> Point {
        match self {
            Command::Between(a, b) => {
                let a_coords = map.get(a).unwrap().solve(map);
                let b_coords = map.get(b).unwrap().solve(map);

                (
                    (a_coords.0 + b_coords.0) / 2.0,
                    (a_coords.1 + b_coords.1) / 2.0,
                )
            }
            Command::From(coords, a) => {
                let from_coords = map.get(a).unwrap().solve(map);

                (coords.0 + from_coords.0, coords.1 + from_coords.1)
            }
            Command::At(coords) => *coords,
        }
    }
}

fn gauss_jordan(matrix: &mut [Vec<f64>], n: usize) {
    const EPSILON: f64 = 1e-9;

    let rows = matrix.len();
    let cols = n + 2;
    let mut pivot_row = 0;

    for col in 0..n {
        if pivot_row == rows {
            break;
        }

        // Find the largest available pivot.
        let mut best = pivot_row;

        for row in pivot_row + 1..rows {
            if matrix[row][col].abs() > matrix[best][col].abs() {
                best = row;
            }
        }

        // Skip columns without a valid pivot.
        if matrix[best][col].abs() < EPSILON {
            continue;
        }

        // Move the pivot into position.
        matrix.swap(pivot_row, best);

        // Normalise the pivot row.
        let pivot = matrix[pivot_row][col];

        for j in 0..cols {
            matrix[pivot_row][j] /= pivot;
        }

        // Eliminate this variable from every other row.
        for row in 0..rows {
            if row == pivot_row {
                continue;
            }

            let factor = matrix[row][col];

            for j in 0..cols {
                matrix[row][j] -= factor * matrix[pivot_row][j];
            }
        }

        pivot_row += 1;
    }
}

//Doesnt work with gauss-jordan as we have multiple definitions of some points
//#[aoc_generator(day7)]
//pub fn input_generator(input: &str) -> HashMap<String, Command> {
//    let mut map: HashMap<String, Command> = HashMap::new();
//
//    input.lines().for_each(|ln| {
//        let words: Vec<&str> = ln.split_whitespace().collect();
//
//        match words[2] {
//            "at" => {
//                let coords: Vec<f64> = words[3]
//                    .split(",")
//                    .map(|v| v.parse::<f64>().unwrap())
//                    .collect();
//                let c = Command::At((coords[0], coords[1]));
//
//                map.insert(words[0].to_string(), c);
//            }
//            "between" => {
//                let c = Command::Between(words[3].to_string(), words[5].to_string());
//
//                map.insert(words[0].to_string(), c);
//            }
//            _ => {
//                let coords: Vec<f64> = words[2]
//                    .split(",")
//                    .map(|v| v.parse::<f64>().unwrap())
//                    .collect();
//                let c = Command::From((coords[0], coords[1]), words[4].to_string());
//
//                map.insert(words[0].to_string(), c);
//            }
//        }
//    });
//
//    map
//}
//

//Gauss-jordan
#[aoc_generator(day7)]
pub fn input_generator(input: &str) -> Vec<(String, Command)> {
    let mut map: Vec<(String, Command)> = Vec::new();

    input.lines().for_each(|ln| {
        let words: Vec<&str> = ln.split_whitespace().collect();

        match words[2] {
            "at" => {
                let coords: Vec<f64> = words[3]
                    .split(",")
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect();
                let c = Command::At((coords[0], coords[1]));

                map.push((words[0].to_string(), c));
            }
            "between" => {
                let c = Command::Between(words[3].to_string(), words[5].to_string());

                map.push((words[0].to_string(), c));
            }
            _ => {
                let coords: Vec<f64> = words[2]
                    .split(",")
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect();
                let c = Command::From((coords[0], coords[1]), words[4].to_string());

                map.push((words[0].to_string(), c));
            }
        }
    });

    map
}

//#[aoc(day7, part1)]
//pub fn solve_part1(input: &HashMap<String, Command>) -> f64 {
//    let point = input.get("SHOVEL").unwrap().solve(&input);
//
//    println!("{:?}", point);
//
//    1f64
//}

#[aoc(day7, part2)]
pub fn solve_part2(input: &Vec<(String, Command)>) -> f64 {
    let mut indices: HashMap<String, usize> = HashMap::new();

    for (name, command) in input {
        let next = indices.len();
        indices.entry(name.clone()).or_insert(next);

        match command {
            Command::At(_) => {}
            Command::From(_, a) => {
                let next = indices.len();
                indices.entry(a.clone()).or_insert(next);
            }
            Command::Between(a, b) => {
                let next = indices.len();
                indices.entry(a.clone()).or_insert(next);

                let next = indices.len();
                indices.entry(b.clone()).or_insert(next);
            }
        }
    }

    let n = indices.len();
    let mut matrix = vec![vec![0.0_f64; n + 2]; input.len()];

    for (row, (name, command)) in input.iter().enumerate() {
        let col = indices[name];

        match command {
            Command::At((x, y)) => {
                matrix[row][col] = 1.0;
                matrix[row][n] = *x;
                matrix[row][n + 1] = *y;
            }
            Command::From((dx, dy), a) => {
                matrix[row][col] += 1.0;
                matrix[row][indices[a]] -= 1.0;
                matrix[row][n] = *dx;
                matrix[row][n + 1] = *dy;
            }
            Command::Between(a, b) => {
                matrix[row][col] += 2.0;
                matrix[row][indices[a]] -= 1.0;
                matrix[row][indices[b]] -= 1.0;
            }
        }
    }

    gauss_jordan(&mut matrix, n);

    // Find the row where X is uniquely determined.
    const EPSILON: f64 = 1e-9;
    let x_index = indices["X"];

    let row = matrix
        .iter()
        .find(|row| {
            (row[x_index] - 1.0).abs() < EPSILON
                && (0..n).all(|col| col == x_index || row[col].abs() < EPSILON)
        })
        .expect("X has no unique solution");

    //we only care about the last 2 rows
    println!("{:?}", row);
    1.0
}
