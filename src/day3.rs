use std::collections::{HashMap, HashSet};

use itertools::{Itertools, iproduct};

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

            let b1 = t1y + dy;
            let b2 = t1y + dx;

            let p3 = (t1y - dx, t1x + dy);
            let p4 = (t2y - dx, t2x + dy);

            trees.contains(&p3) && trees.contains(&p4)
        })
        .count()
        / 4
}
