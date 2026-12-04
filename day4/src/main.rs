use std::collections::HashSet;

use itertools::Itertools;

fn check(barcode: &str, program: &str) -> bool {
    let mut i = 0;
    for c in barcode.chars() {
        if c != '?' && c != program.chars().nth(i).unwrap() {
            return false;
        }

        i += 1;
        i %= program.len();
    }

    true
}

fn build_choices(barcode: &str, n: usize) -> Vec<HashSet<char>> {
    let mut choices: Vec<HashSet<char>> = vec![HashSet::new(); n];

    for chunk in &barcode.chars().chunks(n) {
        for (i, c) in chunk.enumerate().filter(|&(_, c)| c != '?') {
            choices[i].insert(c);
        }
    }

    choices
}

/// returns None if no valid program is possible, Some(program) if possible
fn try_make_valid(barcode: &str, n: usize) -> Option<String> {
    let choices = build_choices(barcode, n);
    None
}

fn best(barcode: &str) -> usize {
    for n in 0..barcode.len() {
        if let Some(program) = try_make_valid(barcode, n) {
            return program.len();
        }
    }

    barcode.len()
}

fn part1(input: &aoc::Input) -> usize {
    input.lines().map(|line| best(&line)).sum()
}

fn main() {
    let input = aoc::Input::from_args();
    println!("part1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_short() {
        let barcode = "??bg?v??";
        let program = "bvbg";
        assert!(check(barcode, program));

        let barcode = "??bg?v??";
        let program = "rvbg";
        assert!(check(barcode, program));
    }

    #[test]
    fn test_check_full() {
        let barcode = "??bg?v??";
        let program = "bvbgbvbg";
        assert!(check(barcode, program));

        let barcode = "??bg?v??";
        let program = "rrbgrvrr";
        assert!(check(barcode, program));
    }

    #[test]
    fn test_samples_part1_each() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (barcode, expected) in cases {
            assert_eq!(
                part1(&aoc::Input::from_string(barcode)),
                expected,
                "{barcode}"
            );
        }
    }

    #[test]
    fn test_samples_part1_total() {
        let input = aoc::Input::from_string("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???");
        assert_eq!(part1(&input), 16);
    }
}
