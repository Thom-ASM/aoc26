fn findStep(offset: i64, pos: i64) -> i64 {
    if pos <= offset {
        return 0;
    }

    //Solve quadratic from triangle no

    (((1.0 + 8.0 * (pos - offset) as f64).sqrt() - 1.0) / 2.0).ceil() as i64
}

fn findRange(start: i64, end: i64, string: &String) -> String {
    let strLen = string.len() as i64;

    //found an end that fits in original str
    if end <= strLen {
        return string[(start - 1) as usize..end as usize].to_string();
    }

    let start_step = findStep(strLen, start);
    let end_step = findStep(strLen, end);

    let mut ans = String::new();

    // ranges can cross bounds so we tackle each one individually
    for step in start_step..=end_step {
        if step == 0 {
            ans.push_str(&string[(start - 1) as usize..strLen as usize]);
            continue;
        }

        let step_end = strLen + step * (step + 1) / 2;
        let step_start = step_end - step + 1;

        let range_start = start.max(step_start);
        let range_end = end.min(step_end);

        let mapped_start = step + (step_end - range_end);
        let mapped_end = step + (step_end - range_start);

        let range_str = findRange(mapped_start, mapped_end, string);

        ans.extend(range_str.chars().rev());
    }

    ans
}

struct Input {
    val: String,
    start: i64,
    len: i64,
}

#[aoc_generator(day8)]
pub fn input_generator(input: &str) -> Input {
    let lines: Vec<&str> = input
        .lines()
        .map(|v| v.split(": ").collect::<Vec<&str>>()[1])
        .collect();

    Input {
        val: lines[0].to_string(),
        start: lines[1].parse::<i64>().unwrap(),
        len: lines[2].parse::<i64>().unwrap(),
    }
}

#[aoc(day8, part1)]
pub fn solve_part1(input: &Input) -> String {
    let start = input.start;
    findRange(start, start + input.len - 1, &input.val)
}

#[aoc(day8, part2)]
pub fn solve_part2(input: &Input) -> String {
    let start = input.start + 100000000000000;
    findRange(start, start + input.len - 1, &input.val)
}

//ab
//aba
//ababa
//ababaaba
