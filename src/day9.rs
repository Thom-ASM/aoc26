//Bitmask
//1111
//left,down,right,up

#[aoc_generator(day9)]
pub fn input_generator(input: &str) -> Vec<Vec<Vec<u8>>> {
    input
        .lines()
        .map(|ln| {
            ln.split_terminator("")
                .skip(1)
                .map(|s| match s {
                    "." => vec![0b0110, 0b1100, 0b0011, 0b1001, 0b0101, 0b1010],
                    "F" => vec![0b0110],
                    "7" => vec![0b1100],
                    "L" => vec![0b0011],
                    "J" => vec![0b1001],
                    "|" => vec![0b0101],
                    "-" => vec![0b1010],
                    "#" => vec![0b0000],
                    _ => unreachable!(),
                })
                .collect::<Vec<Vec<u8>>>()
        })
        .collect()
}

fn calcDist(cell: &Vec<u8>, x: usize, y: usize) -> i64 {
    if cell.len() == 1 {
        let n = match cell[0] {
            0b0101 => 2,  // |
            0b1010 => 3,  // -
            0b0110 => 5,  // F
            0b1100 => 7,  // 7
            0b0011 => 11, // L
            0b1001 => 13, // J
            0b0000 => 0,  // #
            _ => unreachable!("Invalid trace mask"),
        };

        return n * (1 + y + 1000 * x) as i64;
    }
    0
}

#[aoc(day9, part1)]
pub fn solve_part1(input: &[Vec<Vec<u8>>]) -> i64 {
    let height = input.len();
    let width = input[0].len();
    let mut input = input.to_vec();

    //mask
    //left,down,right,up

    let left_mask = 0b1000;
    let down_mask = 0b0100;
    let right_mask = 0b0010;
    let up_mask = 0b0001;

    // init queue

    let mut queue: Vec<(usize, usize)> = vec![];
    for (y, rows) in input.iter().enumerate() {
        for (x, cols) in rows.iter().enumerate() {
            if !cols.is_empty() {
                queue.push((x, y));
            }
        }
    }

    // exhaust queue
    while let Some((x, y)) = queue.pop() {
        let orig_size = input[y][x].len();

        let x = x as isize;
        let y = y as isize;

        let dirs = [
            (x - 1, y, left_mask, right_mask),
            (x + 1, y, right_mask, left_mask),
            (x, y - 1, up_mask, down_mask),
            (x, y + 1, down_mask, up_mask),
        ];

        for (nx, ny, direction, opposite) in dirs {
            let neighbour = if nx < 0 || ny < 0 || ny >= height as isize || nx >= width as isize {
                vec![0b0000]
            } else {
                input[ny as usize][nx as usize].clone()
            };

            input[y as usize][x as usize].retain(|candidate| {
                neighbour
                    .iter()
                    .any(|other| (candidate & direction != 0) == (other & opposite != 0))
            });
        }

        // Only add back to queue if possibilities have changed
        if input[y as usize][x as usize].len() < orig_size {
            for (nx, ny, _, _) in dirs {
                if nx >= 0 && ny >= 0 && ny < height as isize && nx < width as isize {
                    let nx = nx as usize;
                    let ny = ny as usize;

                    if input[ny][nx].len() > 1 {
                        queue.push((nx, ny));
                    }
                }
            }
        }
    }

    let mut ans = 0;

    for (y, row) in input.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            ans += calcDist(col, x, y);
        }
    }
    ans
}

#[aoc(day9, part2)]
pub fn solve_part2(_input: &[Vec<Vec<u8>>]) -> i64 {
    todo!()
}
