use std::println;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(input: &str) {
    let program = input.lines().next().unwrap();

    let mut current_index = 0;
    let mut distances: Vec<usize> = Vec::new();
    for next_waypoint in program.chars() {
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

        println!(
            "next waypoint: {} (index: {}), distance between two waypoint: {}",
            next_waypoint, next_waypoint_position, new_distance
        );
        current_index += new_distance;
        distances.push(new_distance);
    }

    println!(
        "total distance: {}, debug: {:?}",
        distances.iter().sum::<usize>(),
        distances
    );
}
