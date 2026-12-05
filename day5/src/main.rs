mod button;
mod parse;
mod tests;
mod tree;

use std::iter::repeat_n;

use button::Button;
use itertools::Itertools;
use tree::Buttons;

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
    let mut cache: [Option<Buttons>; 10000] = [const { None }; 10000];

    let first = Buttons::new(0, buttons);
    let mut orders: Vec<usize> = first.unique_values().collect();
    cache[0] = Some(first);

    while !orders.is_empty() {
        let mut new_orders = vec![];
        for order in &orders {
            if cache[*order].is_none() {
                let buttons = Buttons::new(*order, buttons);
                new_orders.extend(buttons.unique_values());
                cache[*order] = Some(buttons);
            }
        }
        orders = new_orders;
    }

    cache
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_some())
        .map(|(i, _)| i)
        .sum()
}

fn main() {
    let input = aoc::Input::from_args();
    let buttons: Vec<Button> = input
        .splits(" ")
        .filter_map(|b| Button::parse(&b))
        .collect();

    println!("part1: {}", part1(&buttons));
    println!("part2: {}", part2(&buttons));
}
