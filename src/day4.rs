
#[aoc_generator(day4)]
pub fn input_generator(input: &str) -> Vec<String> {
    input.lines().map(|v| v.to_string()).collect()
}

#[aoc(day4, part1)]
pub fn solve_part1(input: &[String]) -> i32 {
    input
        .iter()
        .map(|code| {
            let bytes = code.as_bytes();

            for slice_len in 1..=bytes.len() {
                let valid_slice = (0..slice_len).all(|idx| {
                    let mut chars = bytes[idx..]
                        .iter()
                        .step_by(slice_len)
                        .filter(|&&c| c != b'?');

                    match chars.next() {
                        Some(target) => chars.all(|c| c == target),
                        None => true,
                    }
                });

                if valid_slice {
                    return slice_len as i32;
                }
            }

            0
        })
        .sum()
}

#[aoc(day4, part2)]
pub fn solve_part2(input: &[String]) -> i32 {
    let single = input.join("");

    solve_part1(&[single])
}
