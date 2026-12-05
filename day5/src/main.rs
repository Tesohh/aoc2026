mod button;
mod parse;
mod tests;

use std::{collections::HashSet, iter::repeat_n};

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

fn part1_imperative(buttons: &[Button]) -> usize {
    let mut seen = HashSet::new();

    for b1 in buttons {
        let res = run_program(&[*b1]);
        if seen.insert(res) {
            // println!("{res}: {b1}");
        }
    }

    for b1 in buttons {
        for b2 in buttons {
            let res = run_program(&[*b1, *b2]);
            if seen.insert(res) {
                // println!("{res}: {b1}{b2}");
            }
        }
    }

    for b1 in buttons {
        for b2 in buttons {
            for b3 in buttons {
                let res = run_program(&[*b1, *b2, *b3]);
                if seen.insert(res) {
                    // println!("{res}: {b1}{b2}{b3}");
                }
            }
        }
    }

    seen.iter().sum()
}

fn part1_perettous(buttons: &[Button]) -> usize {
    let mut values = HashSet::new();

    // Try at most 3 button presses
    for a in buttons {
        let v1 = a.exec(0);
        if values.insert(v1) {
            println!("{v1}: {a}");
        }

        for b in buttons {
            let v2 = b.exec(v1);
            if values.insert(v2) {
                println!("{v2}: {a} {b}");
            }

            for c in buttons {
                let v3 = c.exec(v2);
                if values.insert(v3) {
                    println!("{v3}: {a} {b} {c}");
                }
            }
        }
    }

    values.iter().sum()
}

fn main() {
    let input = aoc::Input::from_args();
    let buttons: Vec<Button> = input
        .splits(" ")
        .filter_map(|b| Button::parse(&b))
        .collect();

    println!("part1 permutations: {}", part1(&buttons));
    println!("part1 imperative: {}", part1_imperative(&buttons));
    println!("part1 peretto: {}", part1_perettous(&buttons));
}
