mod instructions;
mod parse;

use aoc::Vec2i;

use crate::{instructions::Instructions, parse::parse};

fn part1(input: &aoc::Input) -> Vec2i {
    let mut instructions = Instructions::default();
    let stmts = parse(input);

    let shovel_id = instructions.mint_id("SHOVEL");

    for stmt in stmts {
        instructions.apply_stmt(stmt);
    }

    instructions
        .get_constant(shovel_id)
        .expect("SHOVEL to always resolve")
}

fn main() {
    let input = aoc::Input::from_args();
    println!("part1: {}", part1(&input));
}
