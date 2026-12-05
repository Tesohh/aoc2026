mod button;
mod parse;

use std::iter::repeat_n;

use button::Button;
use itertools::Itertools;

fn run_program(program: &[Button]) -> usize {
    program.iter().fold(0, |acc, b| b.exec(acc))
}

/// from itertools docs: permutations with replacements (aka. repetitions) => repeat_n(iter, k).multi_cartesian_product()
/// then chain these permutaitons of size 1,2,3
/// run all programs made by permutations
/// and sum all unique results
fn part1(buttons: &[Button]) -> usize {
    (1..=3)
        .flat_map(|n| repeat_n(buttons.iter().copied(), n).multi_cartesian_product())
        .map(|p| run_program(&p))
        .unique()
        .sum()
}

/// Intuition:
/// say we have these buttons: [4] [/2] [bksp]. start at 0:
///     
///   [4] ->    4
/// 0 [/2] ->   0
///   [bksp] -> 0
///
/// we have "discovered" 4! now try all buttons on it:
///   [4] ->    44
/// 4 [/2] ->   2
///   [bksp] -> 0
/// we have discovered 2 and 44. Now try all buttons on 2 and 44... and so on
///
/// It can be visualized as a tree but i won't draw it in text for obvious reasons...
fn part2(buttons: &[Button]) -> usize {
    let mut seen = [false; 10000];
    let mut discoveries_stack = vec![0];

    while let Some(discovery) = discoveries_stack.pop() {
        for button in buttons {
            let next = button.exec(discovery);

            if next <= 9999 && !seen[next] {
                seen[next] = true;
                discoveries_stack.push(next);
            }
        }
    }

    seen.iter().positions(|&x| x).sum()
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
