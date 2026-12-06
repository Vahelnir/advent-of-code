use core::fmt;
use std::{collections::HashSet, println};

#[derive(PartialEq, Eq, Hash, Clone)]
struct Vector2 {
    x: i32,
    y: i32,
}

impl Vector2 {
    fn is_null(&self) -> bool {
        self.x == 0 && self.y == 0
    }
}

impl fmt::Display for Vector2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Square {
    origin: Vector2,
    direction: Vector2,
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Square {{ origin: {}, direction: {} }}",
            self.origin, self.direction
        )
    }
}

pub fn run(input: &str) {
    let lines = input.lines();
    let grid: Vec<Vec<char>> = lines.map(|line| line.chars().collect()).collect();

    let mut trees: HashSet<Vector2> = HashSet::new();
    let grid_height = grid.len();
    let grid_width = grid[0].len();
    for y in 0..grid_height {
        for x in 0..grid_width {
            if grid[y][x] == '.' {
                continue;
            }

            trees.insert(Vector2 {
                x: x as i32,
                y: y as i32,
            });
        }
    }

    part_one(&trees);
    part_two(&trees);
}

fn part_one(trees: &HashSet<Vector2>) {
    let mut found_squares: HashSet<Square> = HashSet::new();
    for tree in trees {
        found_squares.extend(find_possible_squares(&trees, tree, false));
    }

    for square in &found_squares {
        println!("{}", square);
    }
    println!("squares: {}", found_squares.len());
}

fn part_two(trees: &HashSet<Vector2>) {
    let mut found_squares: HashSet<Square> = HashSet::new();
    for tree in trees {
        found_squares.extend(find_possible_squares(&trees, tree, true));
    }

    for square in &found_squares {
        println!("{}", square);
    }
    println!("squares: {}", found_squares.len());
}

fn find_possible_squares(
    trees: &HashSet<Vector2>,
    tree: &Vector2,
    with_rotation: bool,
) -> HashSet<Square> {
    let mut found_squares: HashSet<Square> = HashSet::new();
    for second_tree in trees {
        let direction = Vector2 {
            x: second_tree.x - tree.x,
            y: if with_rotation {
                second_tree.y - tree.y
            } else {
                0
            },
        };
        if second_tree.x <= tree.x || second_tree.y < tree.y {
            continue;
        }

        let third_tree = Vector2 {
            x: second_tree.x - direction.y,
            y: second_tree.y + direction.x,
        };
        let fourth_tree = Vector2 {
            x: tree.x - direction.y,
            y: tree.y + direction.x,
        };

        let has_third_tree = trees.contains(&third_tree);
        let has_fourth_tree = trees.contains(&fourth_tree);
        if !has_third_tree || !has_fourth_tree {
            continue;
        }

        found_squares.insert(Square {
            origin: tree.clone(),
            direction,
        });
    }

    found_squares
}
