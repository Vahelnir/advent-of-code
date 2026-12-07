pub fn run(input: &str) {
    part_one(input);
    part_two(input);
}

fn part_one(input: &str) {
    let lines = input.lines().filter(|line| !line.trim().is_empty());
    let sum: usize = lines.map(|line| find_pattern(line).len()).sum();
    println!("part one: {sum}");
}

fn part_two(input: &str) {
    let line: String = input.lines().collect();
    let sum: usize = find_pattern(&line).len();
    println!("part two: {sum}");
}

fn find_pattern(line: &str) -> String {
    for slice_size in 1..line.len() {
        if let Some(pattern) = pattern_of_size(line, slice_size) {
            return pattern;
        }
    }

    line.to_string()
}

fn pattern_of_size(line: &str, slice_size: usize) -> Option<String> {
    let mut value_per_index: Vec<Option<char>> = vec![None; slice_size];
    for (index, character) in line.chars().enumerate() {
        if character == '?' {
            continue;
        }

        let value = value_per_index[index % slice_size].get_or_insert(character);
        if *value != character {
            return None;
        }
    }

    let possible_pattern = compute_pattern(&value_per_index);
    // println!("{line} -> {possible_pattern}");
    Some(possible_pattern)
}

fn compute_pattern(value_per_index: &[Option<char>]) -> String {
    value_per_index
        .iter()
        .map(|value| value.unwrap_or('?'))
        .collect()
}
