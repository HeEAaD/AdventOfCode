use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let file = "input.txt";
    let counts = read_to_string(file)
        .unwrap()
        .lines()
        .fold(HashMap::new(), |mut counts, line| {
            let int = line.parse::<i32>().unwrap();
            *counts.entry(int).or_insert(0) += 1;
            counts
        });

    let mut sorted_counts: Vec<(i32, i32)> = counts.into_iter().collect();
    sorted_counts.sort_by(|lhs, rhs| rhs.1.cmp(&lhs.1));

    let answer0: i64 = sorted_counts[..3]
        .iter()
        .map(|&(key, _)| key as i64)
        .product();
    println!("{answer0}");

    let answer1: i64 = sorted_counts[sorted_counts.len() - 3..]
        .iter()
        .map(|&(key, _)| key as i64)
        .product();
    println!("{answer1}");
}
