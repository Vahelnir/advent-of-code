use std::{collections::HashMap, println};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(input: &str) {
    let program = input.lines().next().unwrap();

    part_one(program);
    part_two(program);
}

fn part_one(program: &str) {
    let mut current_index = 0;
    let mut distances: Vec<usize> = Vec::new();
    for next_waypoint in program.chars() {
        let new_distance = get_distance_to_waypoint(current_index, next_waypoint);

        current_index += new_distance;
        distances.push(new_distance);
    }

    println!("total distance: {}", distances.iter().sum::<usize>());
}

fn part_two(program: &str) {
    let mut commands_map = HashMap::<char, i32>::new();
    for command in program.chars() {
        let occurrences = commands_map.entry(command).or_insert(0);
        *occurrences += 1;
    }

    let mut new_program = Vec::<char>::new();

    let mut current_index = 0;
    for _ in 0..program.len() {
        let furthest = find_furthest_available(current_index, &commands_map);
        let (waypoint, distance) = match furthest {
            Some((a, b)) => (a, b),
            None => continue,
        };
        commands_map
            .entry(waypoint)
            .and_modify(|occurrences| *occurrences -= 1);
        new_program.push(waypoint);
        current_index += distance;
        println!("{:?}", furthest)
    }

    println!("total distance is {}", current_index);
}

fn get_distance_to_waypoint(current_index: usize, next_waypoint: char) -> usize {
    let max_index = WAYPOINTS.len();
    let next_waypoint_position = WAYPOINTS
        .iter()
        .position(|item| *item == next_waypoint)
        .unwrap();
    let mapped_position = current_index % WAYPOINTS.len();
    let new_distance = if mapped_position < next_waypoint_position {
        next_waypoint_position - mapped_position
    } else {
        max_index - mapped_position + next_waypoint_position
    };

    new_distance
}

fn find_furthest_available(
    current_index: usize,
    available_commands: &HashMap<char, i32>,
) -> Option<(char, usize)> {
    let mut furthest: Option<(char, usize)> = None;
    // QUESTION: how is this different than doing `for (value, remaining) in available_commands { ... if *remaining <= 0 ... }` ?
    for (&value, &remaining) in available_commands {
        if remaining <= 0 {
            continue;
        }

        let distance = get_distance_to_waypoint(current_index, value);
        if let Some((_, max_distance)) = furthest
            && distance <= max_distance
        {
            continue;
        }

        furthest = Some((value, distance));
    }

    furthest
}
