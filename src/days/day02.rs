use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(input: &str) {
    let program = input.lines().next().unwrap();

    part_one(program);
    part_two(program);
}

fn part_one(program: &str) {
    let mut total_distance = 0;
    for next_waypoint in program.chars() {
        let new_distance = distance_to(total_distance, next_waypoint);

        total_distance += new_distance;
    }

    println!("total distance: {}", total_distance);
}

fn part_two(program: &str) {
    let mut commands_map = HashMap::<char, usize>::new();
    for command in program.chars() {
        let occurrences = commands_map.entry(command).or_insert(0);
        *occurrences += 1;
    }

    let mut total_distance = 0;
    for _ in 0..program.chars().count() {
        let Some((waypoint, distance)) = find_furthest_available(total_distance, &commands_map)
        else {
            continue;
        };
        commands_map
            .entry(waypoint)
            .and_modify(|occurrences| *occurrences -= 1);
        total_distance += distance;
    }

    println!("total distance is {}", total_distance);
}

fn distance_to(current_index: usize, next_waypoint: char) -> usize {
    let length = WAYPOINTS.len();
    let next_waypoint_position = WAYPOINTS
        .iter()
        .position(|item| *item == next_waypoint)
        .expect("should always find the position of a waypoint");
    let mapped_position = current_index % length;

    if mapped_position < next_waypoint_position {
        next_waypoint_position - mapped_position
    } else {
        length - mapped_position + next_waypoint_position
    }
}

fn find_furthest_available(
    current_index: usize,
    available_commands: &HashMap<char, usize>,
) -> Option<(char, usize)> {
    available_commands
        .iter()
        .filter(|&(_, remaining)| *remaining > 0)
        .map(|(&waypoint, _)| (waypoint, distance_to(current_index, waypoint)))
        .max_by_key(|&(_, distance)| distance)
}
