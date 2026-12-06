use std::collections::{HashMap, HashSet, VecDeque};

#[aoc_generator(day6)]
pub fn input_generator(input: &str) -> Vec<String> {
    input.lines().map(|l| l.to_string()).collect()
}

fn bfs_depth(target_depth: i32, corners: i32, grid: &HashMap<i32, Vec<i32>>) -> HashSet<i32> {
    let mut cur_depth = 0;

    let mut queue: VecDeque<i32> = VecDeque::new();
    let mut visited: HashSet<i32> = HashSet::new();

    queue.push_front(corners);
    visited.insert(corners);

    while !queue.is_empty() {
        let in_current_depth = queue.len();

        if cur_depth == target_depth {
            break;
        }

        for _ in 0..in_current_depth {
            let node = queue.pop_front().unwrap();

            //get vals from grid
            for &connected_node in grid.get(&node).unwrap() {
                if visited.insert(connected_node) {
                    queue.push_back(connected_node);
                }
            }
        }

        cur_depth += 1;
    }

    queue.into_iter().collect()
}

fn bfs_target(target_node: i32, start_node: i32, grid: &HashMap<i32, Vec<i32>>) -> i32 {
    let mut cur_depth = 0;

    let mut queue: VecDeque<i32> = VecDeque::new();
    let mut visited: HashSet<i32> = HashSet::new();

    queue.push_front(start_node);
    visited.insert(start_node);

    while !queue.is_empty() {
        let in_current_depth = queue.len();

        for _ in 0..in_current_depth {
            let node = queue.pop_front().unwrap();

            if target_node == node {
                return cur_depth;
            }

            //get vals from grid
            for &connected_node in grid.get(&node).unwrap() {
                if visited.insert(connected_node) {
                    queue.push_back(connected_node);
                }
            }
        }

        cur_depth += 1;
    }
    cur_depth
}

fn manhattan(target_dist: i32, start: (i32, i32)) -> HashSet<(i32, i32)> {
    let mut set: HashSet<(i32, i32)> = HashSet::new();
    for dx in 0..=target_dist {
        let dy = target_dist - dx;
        set.insert((start.0 + dx, start.1 + dy));
        set.insert((start.0 - dx, start.1 + dy));
        set.insert((start.0 + dx, start.1 - dy));
        set.insert((start.0 - dx, start.1 - dy));
    }

    set
}

#[aoc(day6, part1)]
pub fn solve_part1(input: &[String]) -> i32 {
    let mut adj_matrix: HashMap<i32, Vec<i32>> = HashMap::new();

    input.iter().for_each(|val| {
        let mut nodes = val.split("-");

        let connected_node = nodes.next().unwrap().parse::<i32>().unwrap();
        nodes.next().unwrap().split(",").for_each(|node| {
            let nodei32 = node.parse::<i32>().unwrap();

            adj_matrix
                .entry(connected_node)
                .or_insert(vec![])
                .push(nodei32);

            adj_matrix
                .entry(nodei32)
                .or_insert(vec![])
                .push(connected_node);
        });
    });

    //find corners
    let corners: Vec<(&i32, &Vec<i32>)> = adj_matrix
        .iter()
        .filter(|&(_, connections)| connections.len() == 2)
        .collect();

    println!("{:?}", corners);

    //square grid so n*n nodes, center is sqrt n -1
    let center_dist = adj_matrix.len().isqrt() - 1;

    let set1 = bfs_depth(center_dist as i32, *corners[0].0, &adj_matrix);
    let set2 = bfs_depth(center_dist as i32, *corners[1].0, &adj_matrix);

    let mut intersection: HashSet<i32> = set1.intersection(&set2).copied().collect();

    if intersection.len() > 1 {
        let set3 = bfs_depth(center_dist as i32, *corners[2].0, &adj_matrix);
        intersection = set3.intersection(&intersection).copied().collect();
    }
    //lmao jank
    *intersection.iter().next().unwrap()
}

#[aoc(day6, part2)]
pub fn solve_part2(input: &[String]) -> i32 {
    let mut adj_matrix: HashMap<i32, Vec<i32>> = HashMap::new();

    input.iter().for_each(|val| {
        let mut nodes = val.split("-");

        let connected_node = nodes.next().unwrap().parse::<i32>().unwrap();
        nodes.next().unwrap().split(",").for_each(|node| {
            let nodei32 = node.parse::<i32>().unwrap();

            adj_matrix
                .entry(connected_node)
                .or_insert(vec![])
                .push(nodei32);

            adj_matrix
                .entry(nodei32)
                .or_insert(vec![])
                .push(connected_node);
        });
    });

    let d1 = bfs_target(2026, 1, &adj_matrix);
    let d2 = bfs_target(2026, 2, &adj_matrix);
    let d3 = bfs_target(2026, 3, &adj_matrix);

    println!("{:?},{:?},{:?}", d1, d2, d3);

    let set1 = manhattan(d1, (47, 30));
    let set2 = manhattan(d2, (29, 59));

    let mut intersection: HashSet<(i32, i32)> = set1.intersection(&set2).copied().collect();

    if intersection.len() > 1 {
        let set3 = manhattan(d3, (56, 35));
        intersection = set3.intersection(&intersection).copied().collect();
    }
    println!("{:?}", *intersection.iter().next().unwrap());
    println!("{:?}", intersection);

    1
}
