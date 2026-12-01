use std::collections::{HashMap, hash_map};

#[aoc_generator(day1)]
pub fn input_generator(input: &str) -> Vec<i32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[aoc(day1, part1)]
pub fn solve_part1(input: &[i32]) -> i32 {
    let mut map: HashMap<&i32, i32> = HashMap::new();

    input.iter().for_each(|i| {
        let m = map.entry(i).or_insert(0);
        *m += 1;
    });

    let mut sorted: Vec<_> = map.into_iter().collect();

    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    sorted.into_iter().take(3).map(|(n, _)| n).product()
}

#[aoc(day1, part2)]
pub fn solve_part2(input: &[i32]) -> i32 {
    let mut map: HashMap<&i32, i32> = HashMap::new();

    input.iter().for_each(|i| {
        let m = map.entry(i).or_insert(0);
        *m += 1;
    });

    let mut sorted: Vec<_> = map.into_iter().collect();

    sorted.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    sorted.into_iter().take(3).map(|(n, _)| n).product()
}
