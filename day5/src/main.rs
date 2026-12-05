mod button;
mod parse;

use std::iter::repeat_n;

use button::Button;
use itertools::Itertools;

fn run_program(program: &[Button]) -> usize {
    program.iter().fold(0, |acc, b| b.exec(acc))
}

fn part1(buttons: &[Button]) -> usize {
    // from itertools docs: permutations with replacements => repeat_n(iter, k).multi_cartesian_product()
    (1..=3)
        .flat_map(|n| repeat_n(buttons.iter().copied(), n).multi_cartesian_product())
        .map(|p| run_program(&p))
        .unique()
        .sum()
}

fn part2(buttons: &[Button]) -> usize {
    let mut cache: [bool; 10000] = [false; 10000];
    let mut order_stack = vec![0];

    while let Some(order) = order_stack.pop() {
        for button in buttons {
            let result = button.exec(order);
            if result <= 9999 && !cache[result] {
                cache[result] = true;
                order_stack.push(result);
            }
        }
    }

    (0..=9999).filter(|&i| cache[i]).sum()
}

fn main() {
    let input = aoc::Input::from_args();
    let buttons: Vec<Button> = input.splits(" ").filter_map(|b| b.parse().ok()).collect();

    println!("part1: {}", part1(&buttons));
    println!("part2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;

    fn program(s: &str) -> Vec<Button> {
        s.split(" ").filter_map(|s| s.parse().ok()).collect()
    }

    #[test]
    fn test_run() {
        assert_eq!(run_program(&[]), 0);
        assert_eq!(run_program(&program("[9] [oct] [bksp]")), 1);
        assert_eq!(run_program(&program("[9] [/2] [/2]")), 2);
        assert_eq!(run_program(&program("[9] [*9] [1->9]")), 89);
        assert_eq!(run_program(&program("[9] [oct] [9]")), 119);
        assert_eq!(run_program(&program("[9] [*9] [oct]")), 121);
        assert_eq!(run_program(&program("[*7] [0->2] [*5]")), 10);
    }
}
