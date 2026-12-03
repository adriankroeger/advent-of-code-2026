use std::{collections::HashMap, io};

fn main() {
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("Couldn't read input");

    let solution = solve_part_one(&buf);
    println!("A robot with this program would travel a total distance of {solution}");

    let solution = solve_part_two(&buf);
    println!("A robot with this program can travel at max a total distance of {solution}");
}

fn solve_part_two(input: &String) -> i32 {
    let mut map: HashMap<char, usize> = HashMap::new();
    for c in input.trim().chars() {
        let c = map.entry(c).or_insert(0);
        *c += 1;
    }

    let mut new_input = String::new();
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(n) = map.get(&c) {
            new_input.push_str(&String::from(c).repeat(*n));
        }
    }

    solve_part_one(&new_input)
}

fn solve_part_one(input: &String) -> i32 {
    let mut cur = 'r';
    let mut total = 0;
    for c in input.trim().chars() {
        total += distance(&cur, &c);
        cur = c;
    }

    total
}

fn distance(from: &char, to: &char) -> i32 {
    let s_from = to_scalar(from);
    let s_to = to_scalar(to);

    let diff = s_to - s_from;
    if diff < 1 {
        6 + diff
    } else {
        diff
    }
}

fn to_scalar(color: &char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected color {color}!"),
    }
}
