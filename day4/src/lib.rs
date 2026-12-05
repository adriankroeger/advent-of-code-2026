use std::iter;

pub fn solve_one(barcode: String) -> usize {
    let result = find_pattern(&barcode);
    result.len()
}

pub fn solve(barcodes: Vec<String>) -> usize {
    barcodes.iter().map(|s| solve_one(s.to_string())).sum()
}

fn find_pattern(barcode: &String) -> &str {
    let len = barcode.len();
    for i in 1..len {
        if !check_equality_with_wildcard(&barcode[i..], &barcode[..len - i]) {
            continue;
        }

        if resolve_match(barcode, i) {
            return &barcode[..i];
        }
    }

    return &barcode;
}

fn check_equality_with_wildcard(left: &str, right: &str) -> bool {
    if left.len() == right.len() {
        for (l, r) in iter::zip(left.chars(), right.chars()) {
            if l != r && l != '?' && r != '?' {
                return false;
            }
        }
        true
    } else {
        false
    }
}

fn resolve_match(barcode: &String, index: usize) -> bool {
    let mut resolution: Vec<char> = barcode.chars().collect();
    for (i, c) in barcode.chars().enumerate() {
        if i + index >= barcode.len() {
            break;
        }
        if c == '?' && resolution[index + i] == '?' {
            resolution[index + i] = resolution[i];
        } else if c == '?' {
            if resolution[i] == '?' {
                resolution[i] = resolution[index + i];
            } else if resolution[index + i] != resolution[i] {
                return false;
            }
        } else if resolution[index + i] == '?' {
            resolution[index + i] = c;
        }
    }
    // println!("instructions: {:?}", &resolution[..index]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_solves_legible_barcode() {
        assert_eq!(solve_one(String::from("rgbrgbrgbr")), 3);
    }

    #[test]
    fn it_solves_illegible_barcode() {
        assert_eq!(solve_one(String::from("?rv")), 2);
    }

    #[test]
    fn it_solves_fully_illegible_barcode() {
        assert_eq!(solve_one(String::from("???")), 1);
    }

    #[test]
    fn it_solves_example() {
        let input = vec![
            String::from("rgbrgbrgbr"),
            String::from("?rv"),
            String::from("o??v???y"),
            String::from("??bg?v??"),
            String::from("??b?????"),
            String::from("???"),
        ];

        assert_eq!(solve(input), 16);
    }

    #[test]
    fn it_accepts_empty_string() {
        assert_eq!(solve_one(String::new()), 0);
    }

    #[test]
    fn it_accepts_empty_vec() {
        let empty_vec: Vec<String> = Vec::new();
        assert_eq!(solve(empty_vec), 0);
    }

    #[test]
    fn it_finds_pattern() {
        assert_eq!(find_pattern(&String::from("ovyvoovy")), "ovyvo");
    }

    #[test]
    fn it_finds_pattern_in_non_repeating_string() {
        assert_eq!(find_pattern(&String::from("nonrepeating")), "nonrepeating");
    }

    #[test]
    fn it_finds_pattern_in_empty_string() {
        assert_eq!(find_pattern(&String::new()), "");
    }

    #[test]
    fn it_checks_equality_without_wildcard() {
        assert!(check_equality_with_wildcard(
            &String::from("hellorust"),
            &String::from("hellorust")
        ));
        assert!(!check_equality_with_wildcard(
            &String::from("hellorust"),
            &String::from("helloworld")
        ));
    }

    #[test]
    fn it_checks_equality_with_wildcard() {
        assert!(check_equality_with_wildcard(
            &String::from("??bg?v??"),
            &String::from("bvbgbvbg")
        ));
        assert!(!check_equality_with_wildcard(
            &String::from("o??v???y"),
            &String::from("o??v??y")
        ));
    }

    #[test]
    fn it_checks_equality_with_only_wildcards() {
        assert!(check_equality_with_wildcard(
            &String::from("?????"),
            &String::from("?????")
        ));
        assert!(!check_equality_with_wildcard(
            &String::from("?????"),
            &String::from("????")
        ));
    }
}
