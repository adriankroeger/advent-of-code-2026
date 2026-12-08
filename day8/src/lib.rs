pub fn solve_part_one(input: &[String]) -> String {
    assert_eq!(input.len(), 3);
    let input: Vec<&str> = input
        .iter()
        .map(|s| {
            let v: Vec<&str> = s.split(": ").collect();
            v[1]
        })
        .collect();

    let seed = input[0];
    let start = input[1].parse::<usize>().unwrap();
    let length = input[2].parse::<usize>().unwrap();

    solve(seed, start, length)
}

pub fn solve_part_two(input: &[String]) -> String {
    assert_eq!(input.len(), 3);
    let input: Vec<&str> = input
        .iter()
        .map(|s| {
            let v: Vec<&str> = s.split(": ").collect();
            v[1]
        })
        .collect();

    let seed = input[0];
    let start = input[1].parse::<usize>().unwrap();
    let length = input[2].parse::<usize>().unwrap();

    solve(seed, start + 100000000000000, length)
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();
    for i in start..(start + length) {
        let j = trace_back(i, seed.len());
        let deciphered = seed.chars().nth(j - 1).unwrap();
        password.push(deciphered);
    }

    password
}

fn trace_back(i: usize, n: usize) -> usize {
    let mut j = i;
    while j > n {
        j = trace_once(j, n);
    }
    j
}

fn trace_once(i: usize, n: usize) -> usize {
    let i1 = i - n - 1;
    let radix = (8 * i1 + 1) as f64;
    let s = 0.5 * (radix.sqrt() - 1.);
    let s = s.floor() as usize + 1;
    let d = 0.5 * (s * (s - 1)) as f64;
    let d = i1 - d as usize;
    let j = 2 * s - 1 - d;
    j
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_traces_once() {
        assert_eq!(trace_once(17, 5), 8);
    }

    #[test]
    fn it_traces_back() {
        assert_eq!(trace_back(65, 5), 2);
    }

    #[test]
    fn it_solves() {
        assert_eq!(solve("abcde", 60, 8), "dceacbed");
    }
}
