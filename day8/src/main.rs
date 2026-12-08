use std::io;

use day8::{solve_part_one, solve_part_two};

fn main() {
    let lines: Vec<String> = io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .map(|s| String::from(s.trim()))
        .collect();

    println!("The password is {}.", solve_part_one(&lines));
    println!("The new password is {}.", solve_part_two(&lines));
}
