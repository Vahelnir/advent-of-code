use std::collections::HashSet;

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
    let line_size = line.len();
    for slice_size in 1..line_size {
        let mut possible_values_per_index = vec![HashSet::<char>::new(); slice_size];
        for (index, character) in line.chars().enumerate() {
            if character == '?' {
                continue;
            }

            possible_values_per_index[index % slice_size].insert(character);
        }

        let has_no_overlap = possible_values_per_index.iter().all(|set| set.len() <= 1);
        if has_no_overlap {
            let possible_pattern = compute_pattern(&possible_values_per_index);
            // println!("{line} -> {possible_pattern}");
            return possible_pattern;
        }
    }

    line.to_string()
}

fn compute_pattern(possible_values_per_index: &[HashSet<char>]) -> String {
    possible_values_per_index
        .iter()
        .map(|set| set.iter().next().copied().unwrap_or('?'))
        .collect()
}
