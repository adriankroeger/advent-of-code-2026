use std::collections::HashMap;
use std::io;

fn main() {
    let mut map: HashMap<u32, u32> = HashMap::new();

    let mut buf = String::new();
    while let Ok(n) = io::stdin().read_line(&mut buf)
        && n > 0
    {
        let id: u32 = match buf.trim().parse() {
            Ok(i) => i,
            Err(_) => {
                buf.clear();
                continue;
            }
        };

        let count = map.entry(id).or_insert(0);
        *count += 1;

        buf.clear();
    }

    let mut top_three = [(0u32, 0u32); 3];

    let mut lst_three = [(0u32, u32::MAX); 3];

    for (k, v) in map {
        if v > top_three[0].1 {
            top_three[2] = top_three[1];
            top_three[1] = top_three[0];
            top_three[0] = (k, v);
        } else if v > top_three[1].1 {
            top_three[2] = top_three[1];
            top_three[1] = (k, v);
        } else if v > top_three[2].1 {
            top_three[2] = (k, v);
        }

        if v < lst_three[0].1 {
            lst_three[2] = lst_three[1];
            lst_three[1] = lst_three[0];
            lst_three[0] = (k, v);
        } else if v < lst_three[1].1 {
            lst_three[2] = lst_three[1];
            lst_three[1] = (k, v);
        } else if v < lst_three[2].1 {
            lst_three[2] = (k, v);
        }
    }

    println!("{top_three:?}");
    let factor = top_three[0].0 * top_three[1].0 * top_three[2].0;
    println!("Multiplying the three most common IDs together gives {factor}");

    println!("{lst_three:?}");
    let factor_lst = lst_three[0].0 * lst_three[1].0 * lst_three[2].0;
    println!("Multiplying the three least common IDs togehter gives {factor_lst}");
}
