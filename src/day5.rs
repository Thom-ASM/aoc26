use std::collections::{HashSet, VecDeque};

use itertools::{Itertools, repeat_n};
// Generates all permutations WITH replacement for lengths 1, 2, and 3
#[aoc_generator(day5)]
pub fn input_generator(input: &str) -> Vec<String> {
    input
        .split(" ")
        .map(|v| v.replace("[", "").replace("]", "").to_string())
        .collect()
}

fn handle_input(input: &mut i64, operand: &str) {
    let orig = *input;
    match operand {
        "*9" => *input *= 9,
        "7" => *input = (*input * 10) + 7,
        "0->2" => {
            *input = input
                .clone()
                .to_string()
                .replace("0", "2")
                .parse::<i64>()
                .unwrap()
        }
        "*6" => *input *= 6,
        "9" => *input = (*input * 10) + 9,
        "oct" => *input = format!("{input:o}").parse::<i64>().unwrap(),
        "bksp" => *input /= 10,
        "1->9" => {
            *input = input
                .clone()
                .to_string()
                .replace("1", "9")
                .parse::<i64>()
                .unwrap()
        }
        "/3" => *input /= 3,
        //REMOVE
        "/2" => *input /= 2,
        _ => panic!("invalid operand"),
    }

    //DOesnt matter pt1 never goes beyond 9999 anyway

    if *input > 9999 {
        *input = orig
    }
}

#[aoc(day5, part1)]
pub fn solve_part1(input: &[String]) -> i64 {
    let mut seen: HashSet<i64> = HashSet::new();

    let combinations: Vec<Vec<&String>> = (1..=3)
        .flat_map(|k| repeat_n(input.iter(), k).multi_cartesian_product())
        .collect();

    combinations.iter().for_each(|combination| {
        let mut num: i64 = 0;

        combination.iter().for_each(|op| {
            handle_input(&mut num, op);
        });

        seen.insert(num);
    });

    seen.iter().sum()
}

#[aoc(day5, part2)]
pub fn solve_part2(input: &[String]) -> i64 {
    //bfs approach

    let mut q: VecDeque<i64> = VecDeque::new();
    let mut seen: HashSet<i64> = HashSet::new();

    seen.insert(0);
    q.push_back(0);

    // we can bfs this as we want to search at each input
    // so it we dont need to calc all combinations
    // we can just do it on the fly
    while let Some(num) = q.pop_front() {
        for v in input {
            let mut next = num;
            handle_input(&mut next, v);
            //not seen
            if seen.insert(next) {
                q.push_back(next);
            }
        }
    }

    seen.iter().sum()
}
