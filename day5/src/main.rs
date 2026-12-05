mod button;
mod parse;
mod tests;

use std::iter::repeat_n;

use button::Button;
use itertools::{Itertools, chain};

fn run_program(program: &[Button]) -> usize {
    program.iter().fold(0, |acc, b| b.exec(acc))
}

fn part1(buttons: &[Button]) -> usize {
    // from itertools docs: If you are looking for permutations with replacements, use repeat_n(iter, k).multi_cartesian_product() instead.
    chain!(
        repeat_n(buttons.iter().copied(), 1).multi_cartesian_product(),
        repeat_n(buttons.iter().copied(), 2).multi_cartesian_product(),
        repeat_n(buttons.iter().copied(), 3).multi_cartesian_product()
    )
    .map(|p| run_program(&p))
    .unique()
    .sum()
}

fn main() {
    let input = aoc::Input::from_args();
    let buttons: Vec<Button> = input
        .splits(" ")
        .filter_map(|b| Button::parse(&b))
        .collect();

    println!("part1: {}", part1(&buttons));
}
