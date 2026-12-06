use std::{
    cmp,
    collections::{HashMap, HashSet, VecDeque},
};

fn parse(instructions: &Vec<String>) -> HashMap<u32, Vec<u32>> {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for instruction in instructions {
        let v: Vec<&str> = instruction.split("-").collect();
        if let [origin, adjacent] = v[..] {
            let origin = origin.parse::<u32>().unwrap();
            for adj in adjacent.split(",").map(|s| s.parse::<u32>().unwrap()) {
                match graph.get_mut(&origin) {
                    Some(vs) => vs.push(adj),
                    None => {
                        graph.insert(origin, vec![adj]);
                    }
                };

                match graph.get_mut(&adj) {
                    Some(vs) => vs.push(origin),
                    None => {
                        graph.insert(adj, vec![origin]);
                    }
                }
            }
        }
    }

    graph
}

pub fn solve_part_one(instructions: &Vec<String>) -> u32 {
    let graph = parse(instructions);
    let corners = graph
        .iter()
        .filter(|v: &(&u32, &Vec<u32>)| v.1.len() == 2)
        .map(|v| *v.0);

    let mut node_count: HashMap<u32, u32> = HashMap::new();
    let max_depth = ((graph.len() as f64).sqrt() - 1.) as u32;
    let mut execution_query: VecDeque<(u32, u32)> = VecDeque::new();
    for c in corners {
        let mut visits: HashSet<u32> = HashSet::new();
        execution_query.push_back((c, 0));
        while let Some((v, d)) = execution_query.pop_front() {
            if visits.contains(&v) {
                continue;
            }
            visits.insert(v);
            let count = node_count.entry(v).or_insert(0);
            *count += 1;
            if d >= max_depth {
                continue;
            }
            for u in graph.get(&v).unwrap() {
                if visits.contains(u) {
                    continue;
                }
                execution_query.push_back((*u, d + 1));
            }
        }
    }
    let center_node = node_count.iter().max_by(|&x, &y| (x.1).cmp(y.1)).unwrap().0;

    *center_node
}

pub fn solve_part_two(instructions: &Vec<String>) -> (i32, i32) {
    let graph = parse(instructions);
    let first_corner = graph
        .iter()
        .filter(|v: &(&u32, &Vec<u32>)| v.1.len() == 2)
        .map(|v| *v.0)
        .next()
        .unwrap();

    let mut coordinates: HashMap<u32, (usize, usize)> = HashMap::new();
    coordinates.insert(first_corner, (0, 0));
    let mut execution_query: VecDeque<(u32, u32)> = VecDeque::new();
    for (i, v) in graph.get(&first_corner).unwrap().iter().enumerate() {
        coordinates.insert(*v, (i, 1 - i));
        execution_query.push_back((first_corner, *v));
    }
    while let Some((origin, v)) = execution_query.pop_front() {
        let us = graph.get(&v).unwrap();

        for u in us {
            if coordinates.contains_key(u) {
                continue;
            }
            let mut resolved: Vec<&u32> = Vec::new();
            for w in graph.get(u).unwrap() {
                if coordinates.contains_key(w) && *w != v {
                    resolved.push(w);
                }
            }

            let c_origin = coordinates.get(&origin).unwrap();
            let c_v = coordinates.get(&v).unwrap();
            if resolved.is_empty() {
                let c_u = (2 * c_v.0 - c_origin.0, 2 * c_v.1 - c_origin.1);
                coordinates.insert(*u, c_u);
            } else if resolved.len() == 1 {
                let c_w = coordinates.get(resolved[0]).unwrap();
                let c_u = (cmp::max(c_v.0, c_w.0), cmp::max(c_v.1, c_w.1));
                coordinates.insert(*u, c_u);
            } else {
                panic!("{origin}->{v}->{u}: {:?}", resolved);
            }

            execution_query.push_back((v, *u));
        }
    }

    let c1 = coordinates.get(&1).unwrap();
    let c2 = coordinates.get(&2).unwrap();

    let d_x: i32;
    let m_x: i32;
    let d_y: i32;
    let m_y: i32;
    if 47 - c1.0 as i32 != 29 - c2.0 as i32 {
        d_x = 47 + c1.0 as i32;
        m_x = -1;
    } else {
        d_x = 47 - c1.0 as i32;
        m_x = 1;
    }
    if 30 - c1.1 as i32 != 59 - c2.1 as i32 {
        d_y = 30 + c1.1 as i32;
        m_y = -1;
    } else {
        d_y = 30 - c1.1 as i32;
        m_y = 1;
    }

    let c2026 = coordinates.get(&2026).unwrap();
    (d_x + m_x * c2026.0 as i32, d_y + m_y * c2026.1 as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it() {
        assert!(true)
    }
}
