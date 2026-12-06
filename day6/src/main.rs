use std::io;

use day6::{solve_part_one, solve_part_two};

fn main() {
    let mut buf = String::new();
    let mut instructions = Vec::new();
    while let Ok(n) = io::stdin().read_line(&mut buf)
        && n > 0
    {
        instructions.push(String::from(buf.trim()));
        buf.clear();
    }

    println!(
        "The ID of the light which is exactly in the middle of the grid is {}.",
        solve_part_one(&instructions)
    );
    println!(
        "The coordinates of the light with ID 2026 are {:?}",
        solve_part_two(&instructions)
    );
}
