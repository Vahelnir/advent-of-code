use std::println;

pub fn run(input: &str) {
    let program = input.lines();

    let grid: Vec<Vec<char>> = program.map(|line| line.chars().collect()).collect();
    let mut found_squares = 0;
    for y in 0..grid.len() {
        let Some(row) = grid.get(y) else {
            continue;
        };

        for x in 0..row.len() {
            if !find_tree_at(&grid, y, x) {
                continue;
            }

            found_squares += find_possible_squares(&grid, y, x, false);
        }
    }

    println!("squares: {}", found_squares);
}

fn find_tree_at(grid: &Vec<Vec<char>>, y: usize, x: usize) -> bool {
    let Some(row) = grid.get(y) else {
        return false;
    };

    let Some(&next_cell) = row.get(x) else {
        return false;
    };

    next_cell != '.'
}

fn find_possible_squares(grid: &Vec<Vec<char>>, y: usize, x: usize, with_offset: bool) -> usize {
    let mut found_squares = 0;
    let row_length = grid[0].len();
    for next_cell_x in x + 1..row_length {
        if !find_tree_at(&grid, y, next_cell_x) {
            continue;
        }

        let distance = next_cell_x - x;
        let new_y = y + distance;
        if !find_tree_at(&grid, new_y, next_cell_x) {
            continue;
        }

        if !find_tree_at(&grid, new_y, x) {
            continue;
        }

        found_squares += 1;
    }

    found_squares
}
