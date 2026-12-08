use std::io;

use day7::{solve_part_one, solve_part_two};

fn main() {
    let mut instructions: Vec<String> = Vec::new();
    let mut buf = String::new();
    while let Ok(n) = io::stdin().read_line(&mut buf)
        && n > 0
    {
        instructions.push(String::from(buf.trim()));
        buf.clear();
    }

    println!(
        "The coordinates of the SHOVEL are {:?}",
        solve_part_one(&instructions)
    );
    println!(
        "The coordinates of the X are {:?}",
        solve_part_two(&instructions)
    );
}
