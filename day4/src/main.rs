use std::collections::HashSet;

use itertools::Itertools;

/// Divides the barcode into chunks of size `n`
/// and returns a vector of sets,
/// containing the characters ("choices") found at each "slot".
///
/// For each slot (set):
/// - `slot.len() == 0` -> slot **free**, you can pick any char
/// - `slot.len() == 1` -> slot **must** be that one char
/// - `slot.len() >  1` -> slot **conflict**, can't make a program of size `n`
fn build_choices(barcode: &str, n: usize) -> Vec<HashSet<char>> {
    let mut choices = vec![HashSet::new(); n];

    for chunk in &barcode.chars().chunks(n) {
        for (i, c) in chunk.enumerate().filter(|&(_, c)| c != '?') {
            choices[i].insert(c);
        }
    }

    choices
}

/// Tries building choices for all possible program sizes,
/// until one is found with no conflicts,
/// and returns its size
///
/// If none is found, returns `barcode.len()`,
/// as the only solution is the barcode itself.
fn best(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&n| build_choices(barcode, n).iter().all(|c| c.len() <= 1)) // check no conflicts
        .unwrap_or(barcode.len())
}

fn part1(input: &aoc::Input) -> usize {
    input.lines().map(|line| best(&line)).sum()
}

fn part2(input: &aoc::Input) -> usize {
    best(&input.lines().join(""))
}

fn main() {
    let input = aoc::Input::from_args();
    println!("part1: {}", part1(&input));
    println!("part2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_part2() {
        let input = aoc::Input::from_string(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        );
        assert_eq!(part2(&input), 16);
    }

    fn set(chars: &str) -> HashSet<char> {
        chars.chars().collect()
    }

    #[test]
    fn test_build_choices() {
        assert_eq!(
            build_choices("rgbrgbrgbr", 3),
            vec![set("r"), set("g"), set("b")]
        );

        assert_eq!(
            build_choices("rgbrgbrgyr", 3),
            vec![set("r"), set("g"), set("by")]
        );

        assert_eq!(build_choices("roygbv", 1), vec![set("roygbv")]);
        assert_eq!(build_choices("roygbv", 2), vec![set("ryb"), set("ogv")]);
        assert_eq!(
            build_choices("roygbv", 3),
            vec![set("rg"), set("ob"), set("yv")]
        );

        assert_eq!(build_choices("r?ygb?", 1), vec![set("rygb")]);

        assert_eq!(build_choices("??bg?v??", 1), vec![set("bgv")]);
        assert_eq!(build_choices("??bg?v??", 2), vec![set("b"), set("gv")]);
        assert_eq!(
            build_choices("??bg?v??", 3),
            vec![set("g"), set(""), set("bv")]
        );
        assert_eq!(
            build_choices("??bg?v??", 4),
            vec![set(""), set("v"), set("b"), set("g")]
        );
    }
}
