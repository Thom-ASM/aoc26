#[aoc_generator(day2)]
pub fn input_generator(input: &str) -> Vec<String> {
    input
        .trim()
        .split_terminator("")
        .skip(1)
        .map(|c| c.into())
        .collect()
}

fn getVals(key: &str) -> i8 {
    match key {
        "r" => 0,
        "o" => 1,
        "y" => 2,
        "g" => 3,
        "b" => 4,
        "v" => 5,
        _ => panic!("Unknown waypoint color"),
    }
}

#[aoc(day2, part1)]
pub fn solve_part1(input: &[String]) -> i32 {
    let mut prev: i8 = 0;

    let mut sum: i32 = 0;

    input.iter().for_each(|cur| {
        let val = getVals(cur);
        sum += ((val - prev - 1).rem_euclid(6) + 1) as i32;
        prev = val
    });

    sum
}

#[aoc(day2, part2)]
pub fn solve_part2(input: &[String]) -> i32 {
    let mut sorted = input.to_vec();
    sorted.sort_by_key(|s| "rvbgyo".find(s.as_str()).unwrap());
    solve_part1(&sorted)

}

//I did not write this code, I just copied it so
//I could benchmark it
#[aoc(day2, part2, smart)]
pub fn solve_part2again(input: &[String]) -> i32 {
    let mut counts = [0i32; 6];

    for cur in input {
        counts[getVals(cur) as usize] += 1;
    }

    let mut prev = 0;
    let mut sum = 0;

    for cur in [0i32, 5, 4, 3, 2, 1] {
        let count = counts[cur as usize];

        if count == 0 {
            continue;
        }

        sum += (cur - prev - 1).rem_euclid(6) + 1;
        sum += (count - 1) * 6;

        prev = cur;
    }

    sum
}
