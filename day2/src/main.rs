use std::collections::HashMap;

use itertools::Itertools;

const ROYGBV: &str = "roygbv";

fn find(c: char) -> usize {
    ROYGBV.find(c).expect("c is in roygbv")
}

// assumes current, target in ROYGBV
fn distance(current: char, target: char) -> usize {
    let current = find(current);
    let target = find(target);
    if current < target {
        target - current
    } else {
        6 - current + target
    }
}

fn execute(program: &str) -> usize {
    "r".chars()
        .chain(program.chars())
        .tuple_windows()
        .map(|(c, t)| distance(c, t))
        .sum()
}

fn optimize_bruteforce(program: &str) -> String {
    let mut program = program.to_string();
    let mut optimized = String::new();

    let mut last = 'r';
    for _ in 0..program.len() {
        let best = program
            .chars()
            .map(|c| distance(last, c))
            .position_max()
            .expect("there should always be a best");

        let best_char = program.chars().nth(best).expect("");

        optimized.push(best_char);
        last = best_char;
        program.remove(best);
    }

    optimized
}

fn get_max_distance(program: &str) -> isize {
    let mut counts = program.chars().counts();
    ROYGBV
        .chars()
        .map(|c| (*counts.entry(c).or_default() * ROYGBV.len()) as isize - 1)
        .sum::<isize>()
        + 1
}

fn main() {
    let input = aoc::Input::from_args().raw();
    println!("part1: {}", execute(&input));
    println!(
        "part2 not optimized: {}",
        execute(&optimize_bruteforce(&input))
    );
    println!("part2: {}", get_max_distance(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        //    3    7
        // roygbv|roygbv -> 4

        assert_eq!(distance('g', 'o'), 4);

        //  1 3
        // roygbv|roygbv -> 2
        assert_eq!(distance('o', 'g'), 2);

        //  1      7
        // roygbv|roygbv -> 2
        assert_eq!(distance('o', 'o'), 6);
    }

    #[test]
    fn test_part1() {
        assert_eq!(execute("obbvb"), 16);
        assert_eq!(execute("roygbv"), 11);
        assert_eq!(execute("vbgyor"), 30);
        assert_eq!(execute("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(optimize_bruteforce("vrvbvg"), "rvvvbg");
    }
}
