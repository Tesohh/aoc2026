mod instructions;
mod parse;

use aoc::Vec2i;

use crate::{
    instructions::{Instruction, Instructions, VariableInstruction},
    parse::{Statement, parse},
};

fn statement_to_instruction(stmt: Statement, instructions: &mut Instructions) {
    match stmt {
        Statement::At(key, vec2) => {
            let id = instructions.name_to_id(&key);
            instructions.register_key(id, &Instruction::Constant(vec2));
        }
        Statement::RelativeFrom(key, vec2, other) => {
            let id = instructions.name_to_id(&key);
            let other_id = instructions.name_to_id(&other);

            instructions.register_key(
                id,
                &Instruction::Variable(VariableInstruction::Relative {
                    vec: vec2,
                    other: other_id,
                }),
            );
        }
        Statement::Between(key, a, b) => {
            let id = instructions.name_to_id(&key);
            let a_id = instructions.name_to_id(&a);
            let b_id = instructions.name_to_id(&b);

            instructions.register_key(
                id,
                &Instruction::Variable(VariableInstruction::Between { a: a_id, b: b_id }),
            );
        }
    }
}

fn part1(input: &aoc::Input) -> Vec2i {
    let mut instructions = Instructions::default();
    let stmts = parse(input);

    let shovel_id = instructions.name_to_id("SHOVEL");

    for stmt in stmts {
        statement_to_instruction(stmt, &mut instructions);
    }

    instructions
        .get_constant(shovel_id)
        .expect("SHOVEL to always resolve")
}

fn main() {
    let input = aoc::Input::from_args();
    println!("part1: {}", part1(&input));
}
