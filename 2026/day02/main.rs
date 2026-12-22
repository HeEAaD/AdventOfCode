use std::cmp::{Ordering, Reverse};
use std::fs::read_to_string;

fn main() {
    let program = read_to_string("input.txt").expect("could not read file");

    assert_eq!(run("obbvb"), 16);
    assert_eq!(run("roygbv"), 11);
    assert_eq!(run("vbgyor"), 30);
    assert_eq!(run("vvvvvv"), 35);

    println!("Answer1: {}", run(&program));

    assert_eq!(run_furthest("rybryb"), 32);
    assert_eq!(run_furthest("vrvbvg"), 33);
    assert_eq!(run_furthest("groovyyoyo"), 55);
    assert_eq!(run_furthest("roygbvroygbvroygbv"), 103);

    println!("Answer2: {}", run_furthest(&program));
}

fn run(program: &str) -> u32 {
    let program_ops = make_ops(program);
    run_program_ops(&program_ops)
}

fn run_furthest(program: &str) -> u32 {
    let mut program_ops = make_ops(program);
    // r (0) first, then descending: v, b, g, y, o
    program_ops.sort_by_key(|&op| (op != 0, Reverse(op)));
    run_program_ops(&program_ops)
}

fn run_program_ops(program_ops: &[u8]) -> u32 {
    let mut last_op: u8 = 0;
    let mut distance: u32 = 0;

    for &op in program_ops {
        distance += match op.cmp(&last_op) {
            Ordering::Greater => op - last_op,
            Ordering::Less => 6 - last_op + op,
            Ordering::Equal => 6,
        } as u32;
        last_op = op;
    }

    distance
}

fn make_ops(program: &str) -> Vec<u8> {
    program
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid input: {c}"),
        })
        .collect()
}
