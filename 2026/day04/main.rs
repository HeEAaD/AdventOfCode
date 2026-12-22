use std::fs::read_to_string;

fn main() {
    println!("Answer 1: {}", run("input.txt"));
    println!("Answer 2: {}", run_as_one("input.txt"));
}

fn run(input_file: &str) -> usize {
    read_to_string(input_file)
        .unwrap_or_else(|err| panic!("Error reading file {}: {}", input_file, err))
        .lines()
        .map(shortest_instructions)
        .sum()
}

fn run_as_one(input_file: &str) -> usize {
    let barcode: String = read_to_string(input_file)
        .unwrap_or_else(|err| panic!("Error reading file {}: {}", input_file, err))
        .lines()
        .collect();
    shortest_instructions(&barcode)
}

fn shortest_instructions(code: &str) -> usize {
    let code_chars: Vec<char> = code.chars().collect();

    (1..=code_chars.len())
        .find(|&size| fits(&code_chars, size))
        .expect("Matches at least itself")
}

fn fits(code_chars: &[char], size: usize) -> bool {
    let mut instructions: Vec<char> = code_chars[..size].to_vec();

    for (offset, instruction) in instructions.iter_mut().enumerate() {
        for &c in code_chars[offset..].iter().step_by(size) {
            if *instruction == '?' {
                *instruction = c;
            } else if c != '?' && c != *instruction {
                return false;
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_instructions() {
        assert_eq!(shortest_instructions("???"), 1);
        assert_eq!(shortest_instructions("??b?????"), 1);
        assert_eq!(shortest_instructions("rgbrgbrgbr"), 3);
        assert_eq!(shortest_instructions("?rv"), 2);
        assert_eq!(shortest_instructions("o??v???y"), 5);
        assert_eq!(shortest_instructions("??bg?v??"), 4);
    }

    #[test]
    fn test_sample_input_part1() {
        assert_eq!(run("input_sample0.txt"), 16);
    }

    #[test]
    fn test_sample_input_part2() {
        assert_eq!(run_as_one("input_sample1.txt"), 16);
    }
}
