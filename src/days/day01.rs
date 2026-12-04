use std::collections::HashMap;

struct OccurrenceEntry {
    value: i32,
    count: i32,
}

pub fn run(input: &str) {
    let lines = input.lines().filter(|line| !line.trim().is_empty());

    let mut occurrence_map: HashMap<i32, i32> = HashMap::new();
    for line in lines {
        let count = occurrence_map
            .entry(line.parse::<i32>().unwrap())
            .or_insert(0);
        *count += 1;
    }

    let mut occurrence_entries_list: Vec<OccurrenceEntry> = occurrence_map
        .into_iter()
        .map(|(value, count)| OccurrenceEntry { value, count })
        .collect();
    occurrence_entries_list.sort_by(|a, b| b.count.cmp(&a.count));

    println!("part 1: {}", multiply_slice(&occurrence_entries_list[0..3]));
    println!(
        "part 2: {}",
        multiply_slice(occurrence_entries_list.last_chunk::<3>().unwrap())
    );
}

fn multiply_slice(slice: &[OccurrenceEntry]) -> i64 {
    slice.iter().map(|entry| i64::from(entry.value)).product()
}
