use std::collections::HashSet;

fn main() {
    let input = "[oct] [bksp] [0->2] [*7] [9] [/2] [8] [1->9] [*5]";

    println!("Answer 1: {}", run(input, 3));
    println!("Answer 2: {}", run(input, i32::MAX));
}

fn run(input: &str, max_count: i32) -> i32 {
    let buttons = parse(input);
    let mut frontier = HashSet::from([0]);
    let mut seen = frontier.clone();

    for _ in 0..max_count {
        let mut next: HashSet<i32> = HashSet::new();
        for &value in &frontier {
            for button in &buttons {
                match button {
                    Button::Append(v) => {
                        if value == 0 {
                            next.insert(*v);
                        } else if value < 1000 {
                            next.insert(value * 10 + *v);
                        }
                    }
                    Button::Multiply(v) => {
                        let new_value = value * *v;
                        if new_value <= 9999 {
                            next.insert(new_value);
                        }
                    }
                    Button::Divide(v) => {
                        next.insert(value / v);
                    }
                    Button::Replace(a, b) => {
                        let replaced = value.to_string().replace(&a.to_string(), &b.to_string());
                        next.insert(replaced.parse().unwrap());
                    }
                    Button::Oct => {
                        let new_value = format!("{value:o}").parse().unwrap();
                        if new_value <= 9999 {
                            next.insert(new_value);
                        }
                    }
                    Button::Bksp => {
                        next.insert(value / 10);
                    }
                }
            }
        }

        frontier = &next - &seen;
        seen.extend(next);

        if frontier.is_empty() {
            break;
        }
    }

    seen.iter().sum()
}

fn parse(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::from_string).collect()
}

#[derive(Debug, PartialEq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

impl Button {
    fn from_string(s: &str) -> Button {
        let inner = s
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
            .unwrap_or_else(|| panic!("bad button: {}", s));

        if inner == "oct" {
            Button::Oct
        } else if inner == "bksp" {
            Button::Bksp
        } else if let Some(rest) = inner.strip_prefix("*") {
            Button::Multiply(rest.parse().unwrap())
        } else if let Some(rest) = inner.strip_prefix("/") {
            Button::Divide(rest.parse().unwrap())
        } else if let Some((from, to)) = inner.split_once("->") {
            Button::Replace(from.parse().unwrap(), to.parse().unwrap())
        } else {
            Button::Append(inner.parse().unwrap())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_parses_all_buttons() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(
            parse(input),
            [
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Bksp,
            ]
        );
    }

    #[test]
    fn run_sums_values() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(run(input, 3), 4268);
        assert_eq!(run(input, i32::MAX), 35332647);
    }
}
