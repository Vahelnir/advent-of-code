use std::println;

pub fn run(input: &str) {
    let program = input.lines();

    let grid: Vec<Vec<char>> = program.map(|line| line.chars().collect()).collect();
    let mut display_grid: Vec<Vec<char>> = grid.clone();
    let mut found_squares = 0;
    for y in 0..grid.len() {
        let Some(row) = grid.get(y) else {
            continue;
        };

        for x in 0..row.len() {
            let Some(&cell) = row.get(x) else {
                continue;
            };
            if cell == '.' {
                continue;
            }

            for next_cell_x in x + 1..row.len() {
                let Some(&next_cell) = row.get(next_cell_x) else {
                    continue;
                };
                if next_cell == '.' {
                    continue;
                }

                let distance = next_cell_x - x;
                let new_y = y + distance;
                let Some(&third_point) = grid.get(new_y).and_then(|row| row.get(next_cell_x))
                else {
                    continue;
                };
                if third_point == '.' {
                    continue;
                }

                let Some(&fourth_point) = grid.get(new_y).and_then(|row| row.get(x)) else {
                    continue;
                };
                if fourth_point == '.' {
                    continue;
                }

                println!(
                    "coordinates: ({y}, {x}) '{cell}'  -> ({y}, {next_cell_x}) '{next_cell}' -> ({new_y}, {next_cell_x}) '{third_point}' -> ({new_y}, {x}) '{fourth_point}'",
                );
                display_grid[y][x] = '!';
                display_grid[y][next_cell_x] = '!';
                display_grid[new_y][next_cell_x] = '!';
                display_grid[new_y][x] = '!';

                found_squares += 1;
            }
        }
    }

    let debug_grid: Vec<String> = display_grid
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect();
    println!("{}", debug_grid.join("\n"));

    println!("squares: {}", found_squares);
}
