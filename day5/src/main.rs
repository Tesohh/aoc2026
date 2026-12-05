mod button;
mod parse;
mod tests;

use button::Button;

fn run_program(program: &[Button]) -> usize {
    program.iter().fold(0, |acc, b| b.exec(acc))
}

// fn part1()

fn main() {}
