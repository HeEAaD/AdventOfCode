use std::cmp::min;
use std::fs::read_to_string;

fn main() {
    assert_eq!(run("input_sample0.txt"), 1);
    assert_eq!(run("input_sample1.txt"), 1);
    assert_eq!(run("input_sample2.txt"), 2);

    println!("Answer 1: {}", run("input.txt"));

    assert_eq!(run_rotated("input_sample0.txt"), 1);
    assert_eq!(run_rotated("input_sample3.txt"), 1);
    assert_eq!(run_rotated("input_sample4.txt"), 6);
    assert_eq!(run_rotated("input_sample5.txt"), 196);

    println!("Answer 2: {}", run_rotated("input.txt"));
}

fn run(map_file: &str) -> i32 {
    let grid = make_grid(map_file);

    let width = grid[0].len();
    let height = grid.len();
    let mut squares = 0;

    for row in 0..grid.len() - 1 {
        for col in 0..grid[row].len() - 1 {
            if !grid[row][col] {
                continue;
            }
            let max_size = min(height - row - 1, width - col - 1);
            for size in 1..=max_size {
                if grid[row][col + size] && grid[row + size][col + size] && grid[row + size][col] {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn run_rotated(map_file: &str) -> i32 {
    let grid = make_grid(map_file);

    let width = grid[0].len();
    let height = grid.len();
    let mut squares = 0;

    for row in 0..grid.len() - 1 {
        for col in 0..grid[row].len() - 1 {
            if !grid[row][col] {
                continue;
            }
            let max_size_a = min(width - row - 1, height - col - 1);
            // Start a from 0 to avoid duplicates by rotating backwards
            for a in 1..=max_size_a {
                for b in 0..=col {
                    if row + a + b < height
                        && grid[row + b][col + a]
                        && grid[row + b + a][col + a - b]
                        && grid[row + a][col - b]
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn make_grid(map_file: &str) -> Vec<Vec<bool>> {
    read_to_string(map_file)
        .expect("could not open map file")
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unexpected char {:?}", c),
                })
                .collect()
        })
        .collect()
}
