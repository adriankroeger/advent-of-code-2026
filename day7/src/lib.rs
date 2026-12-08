use std::{collections::HashMap, hash::Hash};

use regex::{Captures, Regex};

use Instruction::{At, Between, From};
use z3::{Solver, ast::Int};

#[derive(Debug, Hash, Eq, PartialEq)]
enum Instruction<'a> {
    At(i64, i64),
    From(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

fn capture_to_i64(capture: &Captures, index: usize) -> Option<i64> {
    if let Some(m) = capture.get(index) {
        m.as_str().parse::<i64>().ok()
    } else {
        None
    }
}

fn parse<'a>(instructions: &'a str) -> HashMap<&'a str, Vec<Instruction<'a>>> {
    let mut instruction_map = HashMap::new();
    let re_at = Regex::new(r"(\S+) is at (\d+),(\d+)").unwrap();
    let re_from = Regex::new(r"(\S+) is ([+-]\d+),([+-]\d+) from (\S+)").unwrap();
    let re_between = Regex::new(r"(\S+) is between (\S+) and (\S+)").unwrap();

    for capture in re_at.captures_iter(instructions) {
        let location = capture.get(1).unwrap().as_str();
        let p_x = capture_to_i64(&capture, 2).unwrap();
        let p_y = capture_to_i64(&capture, 3).unwrap();

        let entry = instruction_map.entry(location).or_insert(Vec::new());
        entry.push(At(p_x, p_y));
    }
    for capture in re_from.captures_iter(instructions) {
        let location = capture.get(1).unwrap().as_str();
        let p_dx = capture_to_i64(&capture, 2).unwrap();
        let p_dy = capture_to_i64(&capture, 3).unwrap();
        let d_location = capture.get(4).unwrap().as_str();

        let entry = instruction_map.entry(location).or_insert(Vec::new());
        entry.push(From(p_dx, p_dy, d_location));
    }
    for capture in re_between.captures_iter(instructions) {
        let location = capture.get(1).unwrap().as_str();
        let location1 = capture.get(2).unwrap().as_str();
        let location2 = capture.get(3).unwrap().as_str();

        let entry = instruction_map.entry(location).or_insert(Vec::new());
        entry.push(Between(location1, location2));
    }

    instruction_map
}

pub fn solve_part_one(instructions: &[String]) -> (i64, i64) {
    solve_with_z3(instructions, "SHOVEL")
}

pub fn solve_part_two(instructions: &[String]) -> (i64, i64) {
    solve_with_z3(instructions, "X")
}

fn solve_with_z3(instructions: &[String], node: &str) -> (i64, i64) {
    let joined = instructions.join(" ");
    let instruction_map = parse(&joined);

    let solver = Solver::new();

    let mut symbols: HashMap<&str, (Int, Int)> = HashMap::new();
    for (loc, instr_vec) in &instruction_map {
        symbols.insert(
            *loc,
            (
                Int::fresh_const(&format!("{loc}_x")),
                Int::fresh_const(&format!("{loc}_y")),
            ),
        );

        for instr in instr_vec {
            match instr {
                From(_, _, s) => {
                    symbols.insert(
                        *s,
                        (
                            Int::fresh_const(&format!("{s}_x")),
                            Int::fresh_const(&format!("{s}_y")),
                        ),
                    );
                }
                Between(s1, s2) => {
                    symbols.insert(
                        *s1,
                        (
                            Int::fresh_const(&format!("{s1}_x")),
                            Int::fresh_const(&format!("{s1}_y")),
                        ),
                    );
                    symbols.insert(
                        *s2,
                        (
                            Int::fresh_const(&format!("{s2}_x")),
                            Int::fresh_const(&format!("{s2}_y")),
                        ),
                    );
                }
                _ => (),
            }
        }
    }

    for (location, instr_vec) in &instruction_map {
        let sym = symbols.get(*location).unwrap();
        for instr in instr_vec {
            match instr {
                At(x, y) => {
                    solver.assert(sym.0.eq(*x));
                    solver.assert(sym.1.eq(*y));
                }
                From(dx, dy, dloc) => {
                    let dsym = symbols.get(*dloc).unwrap();
                    solver.assert((&dsym.0 + *dx).eq(&sym.0));
                    solver.assert((&dsym.1 + *dy).eq(&sym.1));
                }
                Between(loc1, loc2) => {
                    let sym1 = symbols.get(*loc1).unwrap();
                    let sym2 = symbols.get(*loc2).unwrap();
                    solver.assert((&sym1.0 + &sym2.0).eq(&sym.0 * 2));
                    solver.assert((&sym1.1 + &sym2.1).eq(&sym.1 * 2));
                }
            };
        }
    }

    if let Some(solution) = solver.solutions(&symbols[node], false).take(1).next() {
        return (solution.0.as_i64().unwrap(), solution.1.as_i64().unwrap());
    }

    (0, 0)
}
