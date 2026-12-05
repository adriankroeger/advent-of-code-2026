use std::collections::{HashSet, VecDeque};
use regex::Regex;

use Button::*;

#[derive(Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn parse(buttons_str: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let re = Regex::new(r"\[((?<append>\d)|(?<multiply>\*\d)|(?<divide>/\d)|(?<replace>\d->\d)|(?<octal>oct)|(?<backspace>bksp))\]")
        .unwrap();
    for capture in re.captures_iter(buttons_str) {
        if let Some(m) = capture.name("append") {
            let i: u32 = m.as_str()
                .parse()
                .unwrap();
            buttons.push(Append(i));
        } else if let Some(m) = capture.name("multiply") {
            let s = m.as_str().replace("*", "");
            let i: u32 = s.parse()
                .unwrap();
            buttons.push(Multiply(i));
        } else if let Some(m) = capture.name("divide") {
            let s = m.as_str().replace("/", "");
            let i: u32 = s.parse()
                .unwrap();
            buttons.push(Divide(i));
        } else if let Some(m) = capture.name("replace") {
            let nums: Vec<u32> = m.as_str().split("->")
                .map(|s| {
                    let i: u32 = s.parse()
                        .unwrap();
                    i
                })
                .collect();
            buttons.push(Replace(
                *nums.get(0).unwrap(),
                *nums.get(1).unwrap(),
            ));
        } else if let Some(_) = capture.name("octal") {
            buttons.push(Octal);
        } else if let Some(_) = capture.name("backspace") {
            buttons.push(Backspace);
        }
    }
    buttons
}

fn execute(display: u32, button: &Button) -> u32 {
    match button {
        Append(i) => {
            if display == 0 {
                *i
            } else {
                display * 10 + i
            }
        },
        Multiply(i) => display * i,
        Divide(i) => display / i,
        Replace(l, r) => {
            let s = display
                .to_string()
                .replace(&l.to_string(), &r.to_string());

            s.parse().unwrap()
        },
        Octal => {
            let s = format!("{:o}", display);

            s.parse().unwrap()
        },
        Backspace => display / 10,
    }
}

fn bfs_max_depth(buttons: Vec<Button>, max_depth: Option<u32>) -> u32 {
    let mut numbers: HashSet<u32> = HashSet::new();
    let mut sum = 0;
    let mut execution_query: VecDeque<(u32, u32, &Button)> = buttons.iter()
        .filter(|b| match b {
            Append(_) => true,
            Replace(l, r) => *l == 0 && *r != 0,
            _ => false, 
        })
        .map(|b| (0, 1, b))
        .collect();

    while let Some((display, depth, button)) = execution_query.pop_front() {
        let display = execute(display, button);
        let is_valid = display <= 9999 && numbers.insert(display);
        if is_valid {
            sum += display;
        }
        if is_valid && (max_depth.is_none() || depth < max_depth.unwrap()) {
            for b in &buttons {
                execution_query.push_back((display, depth + 1, b));
            }
        }
    }

    sum
}

pub fn solve_part_one(input: &str) -> u32 {
    let buttons = parse(input);
    bfs_max_depth(buttons, Some(3))
}

pub fn solve_part_two(input: &str) -> u32 {
    let buttons = parse(input);
    bfs_max_depth(buttons, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_appends_to_zero() {
        assert_eq!(execute(0, &Append(6)), 6);
    }

    #[test]
    fn it_appends_to_nonzero() {
        assert_eq!(execute(69, &Append(5)), 695);
    }

    #[test]
    fn it_multiplies() {
        assert_eq!(execute(12, &Multiply(8)), 96);
    }

    #[test]
    fn it_divides() {
        assert_eq!(execute(24, &Divide(3)), 8);
    }

    #[test]
    fn it_divides_and_rounds_down() {
        assert_eq!(execute(30, &Divide(4)), 7);
    }

    #[test]
    fn it_replaces_all_instances() {
        assert_eq!(execute(101, &Replace(1, 8)), 808);
    }

    #[test]
    fn it_does_not_replace_if_not_exists() {
        assert_eq!(execute(123, &Replace(5, 3)), 123);
    }

    #[test]
    fn it_converts_to_octal() {
        assert_eq!(execute(173, &Octal), 255);
    }

    #[test]
    fn it_removes_rightmost_digit_on_backspace() {
        assert_eq!(execute(26, &Backspace), 2);
    }

    #[test]
    fn it_leaves_zero_on_backspace() {
        assert_eq!(execute(0, &Backspace), 0);
    }
}