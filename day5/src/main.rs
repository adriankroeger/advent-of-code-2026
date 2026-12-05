use day5::{solve_part_one, solve_part_two};
use std::io;

fn main() {
    let mut buf = String::new();

    if let Ok(_) = io::stdin().read_line(&mut buf) {
        println!(
            "The sum of every number reachable in at most three button presses is {}",
            solve_part_one(buf.trim())
        );
        println!(
            "The sum of every number reachable in any number of button presses is {}",
            solve_part_two(buf.trim())
        );
    }
}
