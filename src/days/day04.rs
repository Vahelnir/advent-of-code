use std::collections::HashSet;

pub fn run(input: &str) {
    let lines = input.lines().filter(|line| !line.trim().is_empty());
    let product: usize = lines.map(find_pattern).sum();
    println!("part one: {product}");
}

fn find_pattern(line: &str) -> usize {
    let line_size = line.len();
    let characters: Vec<char> = line.chars().collect();
    for slice_size in 1..line_size {
        // println!("trying slice size: {slice_size}");
        // let chunk_count = line_size.div_ceil(slice_size);

        let mut possible_values_per_index = vec![HashSet::<char>::new(); slice_size];
        for i in 0..line_size {
            let character = characters[i];
            possible_values_per_index[i % slice_size].insert(character);
        }

        let has_no_overlap = possible_values_per_index
            .iter()
            .find(|&set| set.len() > 2 || set.len() == 2 && !set.contains(&'?'))
            .is_none();
        // println!(
        //     "has no overlap: {has_no_overlap}, debug: {:?} ",
        //     possible_values_per_index
        // );
        if has_no_overlap {
            let possible_pattern = compute_pattern(possible_values_per_index);
            println!("{line} -> {possible_pattern}");
            return slice_size;
        }
    }

    line.len()
}

fn compute_pattern(possible_values_per_index: Vec<HashSet<char>>) -> String {
    possible_values_per_index
        .iter()
        .map(|set| {
            if set.len() == 2 {
                return set
                    .iter()
                    .find(|&value| *value != '?')
                    .expect("to have a non ");
            }

            set.iter().next().expect("to have a value")
        })
        .collect()
}

fn test_pattern(pattern: &str, line: &str) -> bool {
    let pattern_size = pattern.len();
    let mut pattern_chars = pattern.chars();

    let mut characters = line.chars();
    for index in 0..line.len() {
        let character = characters.nth(index).expect("should find the character");
        if character == '?' {
            continue;
        }

        let pattern_character = pattern_chars
            .nth(index % pattern_size)
            .expect("pattern char to be found");
        if character != pattern_character {
            return false;
        }
    }

    true
}
