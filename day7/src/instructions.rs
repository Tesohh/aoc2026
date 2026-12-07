use std::collections::HashMap;

use aoc::Vec2i;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Constant(Vec2i),
    Variable(VariableInstruction),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableInstruction {
    Relative { vec: Vec2i, other: usize },
    BetweenOne { vec: Vec2i, other: usize },
    Between { a: usize, b: usize },
}

#[derive(Default)]
pub struct Instructions {
    constants: HashMap<usize, Vec2i>,
    variables: HashMap<usize, VariableInstruction>,

    dependencies: HashMap<usize, Vec<usize>>, // TBD

    ids: HashMap<String, usize>,
    next_id: usize,
}

impl Instructions {
    fn normalize(&self, instr: &Instruction) -> Instruction {
        match instr {
            Instruction::Variable(VariableInstruction::Relative { vec, other }) => {
                match self.constants.get(other) {
                    Some(other_vec) => Instruction::Constant(*vec + *other_vec),
                    None => *instr,
                }
            }
            Instruction::Variable(VariableInstruction::BetweenOne { vec, other }) => {
                match self.constants.get(other) {
                    Some(other_vec) => Instruction::Constant((*vec + *other_vec) / 2),
                    None => *instr,
                }
            }
            Instruction::Variable(VariableInstruction::Between { a, b }) => {
                match (self.constants.get(a), self.constants.get(b)) {
                    (Some(a_vec), Some(b_vec)) => Instruction::Constant((*a_vec + *b_vec) / 2),
                    (Some(a_vec), None) => Instruction::Variable(VariableInstruction::BetweenOne {
                        vec: *a_vec,
                        other: *b,
                    }),
                    (None, Some(b_vec)) => Instruction::Variable(VariableInstruction::BetweenOne {
                        vec: *b_vec,
                        other: *a,
                    }),
                    _ => *instr,
                }
            }
            _ => *instr,
        }
    }

    // constant -> add straight away, check if any dependency is resolved
    //   if any is resolved, remove dep from dependencies

    // relative -> check if the other exists
    //   does it exist? convert to constant, and register(key, constant)
    //   does it not exist? add entry to dependencies

    // between -> check if the others exist
    //   do they both exist? convert to constant, and register(key, constant)
    //   do they not? add entry(ies) to dependencies
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize() {
        let mut i = Instructions::default();
        i.constants.insert(1, Vec2i::new(1, 1));
        i.constants.insert(2, Vec2i::new(2, 2));
        i.constants.insert(3, Vec2i::new(3, 3));

        assert_eq!(
            i.normalize(&Instruction::Constant(Vec2i::ZERO)),
            Instruction::Constant(Vec2i::ZERO)
        );

        assert_eq!(
            i.normalize(&Instruction::Variable(VariableInstruction::Between {
                a: 1,
                b: 3
            })),
            Instruction::Constant(Vec2i::new(2, 2))
        );

        assert_eq!(
            i.normalize(&Instruction::Variable(VariableInstruction::BetweenOne {
                vec: Vec2i::new(1, 1),
                other: 3
            })),
            Instruction::Constant(Vec2i::new(2, 2))
        );

        assert_eq!(
            i.normalize(&Instruction::Variable(VariableInstruction::BetweenOne {
                vec: Vec2i::new(1, 1),
                other: 4
            })),
            Instruction::Variable(VariableInstruction::BetweenOne {
                vec: Vec2i::new(1, 1),
                other: 4
            })
        );
    }
}
