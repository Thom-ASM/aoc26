use std::collections::{HashMap, HashSet};

use itertools::Itertools;

type point = (i32, i32);

#[aoc_generator(day3)]
pub fn input_generator(input: &str) -> Vec<Vec<String>> {
    input
        .lines()
        .map(|ln| ln.split("").map(|v| v.to_string()).collect())
        .collect()
}

#[aoc(day3, part1)]
pub fn solve_part1(input: &[Vec<String>]) -> usize {
    let mut trees: HashSet<point> = HashSet::new();
    let mut rows: HashMap<i32, Vec<i32>> = HashMap::new();

    //find all trees and rows with treees
    for (y, row) in input.iter().enumerate() {
        for (x, val) in row.iter().enumerate() {
            if val == "#" {
                let (y, x) = (y as i32, x as i32);
                trees.insert((y, x));
                rows.entry(y).or_default().push(x);
            }
        }
    }

    //for each row, check other trees in row for the len
    //then compare against existing trees
    rows.iter()
        .map(|(row, cols)| {
            cols.iter()
                .cartesian_product(cols.iter())
                .filter(|&(&x1, &x2)| {
                    x2 > x1 && {
                        let bottom = *row + (x2 - x1);
                        trees.contains(&(bottom, x1)) && trees.contains(&(bottom, x2))
                    }
                })
                .count()
        })
        .sum()
}

#[aoc(day3, part2)]
pub fn solve_part2(input: &[Vec<String>]) -> usize {
    let mut trees: HashSet<point> = HashSet::new();

    //find all trees and rows with treees
    for (y, row) in input.iter().enumerate() {
        for (x, val) in row.iter().enumerate() {
            if val == "#" {
                let (y, x) = (y as i32, x as i32);
                trees.insert((y, x));
            }
        }
    }

    //instead of comparing trees in a row, lets compare trees against existing trees
    //calc the delta? then check in trees if they exist?

    trees
        .iter()
        .cartesian_product(&trees)
        .filter(|((t1y, t1x), (t2y, t2x))| {
            //calc diff
            if t1y == t2y && t1x == t2x {
                return false;
            }

            let dy = t2y - t1y;

            let dx = t2x - t1x;

            let t3 = (t1y - dx, t1x + dy);
            let t4 = (t2y - dx, t2x + dy);

            trees.contains(&t3) && trees.contains(&t4)
        })
        .count()
        / 4
}

#[aoc(day3, part2, smart)]
pub fn solve_part2smart(input: &[Vec<String>]) -> usize {
    let height = input.len();
    if height == 0 {
        return 0;
    }
    let width = input[0].len();

    // 1. Flat 1D grid for O(1) non-hashing lookups + contiguous Vec of coordinates
    let mut grid = vec![false; height * width];
    let mut trees: Vec<(i32, i32)> = Vec::new();

    for (y, row) in input.iter().enumerate() {
        for (x, val) in row.iter().enumerate() {
            if val == "#" {
                grid[y * width + x] = true;
                trees.push((y as i32, x as i32));
            }
        }
    }

    let w = width as i32;
    let h = height as i32;
    let is_tree = |y: i32, x: i32| -> bool {
        y >= 0 && y < h && x >= 0 && x < w && grid[(y as usize) * width + (x as usize)]
    };

    // 2. Check only unique unordered pairs (i < j), cutting iterations in half
    let mut double_count = 0;
    for (i, &(y1, x1)) in trees.iter().enumerate() {
        for &(y2, x2) in &trees[i + 1..] {
            let dy = y2 - y1;
            let dx = x2 - x1;

            // Check +90° rotation
            if is_tree(y1 - dx, x1 + dy) && is_tree(y2 - dx, x2 + dy) {
                double_count += 1;
            }
            // Check -90° rotation
            if is_tree(y1 + dx, x1 - dy) && is_tree(y2 + dx, x2 - dy) {
                double_count += 1;
            }
        }
    }

    // Each square has 2 pairs of opposite sides, so divide by 2
    double_count / 2
}
