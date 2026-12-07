use aoc::Vec2i;
use std::collections::{HashMap, HashSet};

use crate::parse::Statement;

type Id = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Constant(Vec2i),
    Variable(VariableInstruction),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableInstruction {
    Relative { vec: Vec2i, other: Id },
    BetweenOne { vec: Vec2i, other: Id },
    Between { a: Id, b: Id },
}

#[derive(Default)]
pub struct Instructions {
    constants: HashMap<Id, Vec2i>,
    variables: HashMap<Id, VariableInstruction>,

    dependencies: HashMap<Id, HashSet<Id>>, // id => variables waiting for that value

    ids: HashMap<String, Id>,
    next_id: Id,
}

impl Instructions {
    pub fn apply_stmt(&mut self, stmt: Statement) {
        match stmt {
            Statement::At(key, vec2) => {
                let id = self.mint_id(&key);
                self.register(id, &Instruction::Constant(vec2));
            }
            Statement::RelativeFrom(key, vec2, other) => {
                let id = self.mint_id(&key);
                let other_id = self.mint_id(&other);

                self.register(
                    id,
                    &Instruction::Variable(VariableInstruction::Relative {
                        vec: vec2,
                        other: other_id,
                    }),
                );
            }
            Statement::Between(key, a, b) => {
                let id = self.mint_id(&key);
                let a_id = self.mint_id(&a);
                let b_id = self.mint_id(&b);

                self.register(
                    id,
                    &Instruction::Variable(VariableInstruction::Between { a: a_id, b: b_id }),
                );
            }
        }
    }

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

    fn add_dependency(&mut self, needed: usize, me: usize) {
        self.dependencies
            .entry(needed)
            .and_modify(|e| {
                e.insert(me);
            })
            .or_insert(HashSet::from([me]));
    }

    pub fn register(&mut self, id: usize, instr: &Instruction) {
        let instr = self.normalize(instr);
        match instr {
            Instruction::Constant(vec) => {
                self.constants.insert(id, vec);

                // remove deps queue, delete each from variables, reregister
                if let Some(deps) = self.dependencies.remove(&id) {
                    for key in deps {
                        if let Some(dep) = self.variables.remove(&key) {
                            self.register(key, &Instruction::Variable(dep));
                        }
                    }
                }
            }
            Instruction::Variable(var_instr) => {
                self.variables.insert(id, var_instr);

                match var_instr {
                    VariableInstruction::Relative { vec: _, other }
                    | VariableInstruction::BetweenOne { vec: _, other } => {
                        self.add_dependency(other, id);
                    }
                    VariableInstruction::Between { a, b } => {
                        for other in [a, b] {
                            self.add_dependency(other, id);
                        }
                    }
                }
            }
        }
    }

    pub fn mint_id(&mut self, name: &str) -> usize {
        match self.ids.get(name) {
            Some(&id) => id,
            None => {
                self.ids.insert(name.to_string(), self.next_id);
                self.next_id += 1;
                self.next_id - 1
            }
        }
    }

    pub fn get_constant(&self, id: usize) -> Option<Vec2i> {
        self.constants.get(&id).copied()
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

    #[test]
    fn test_register_key() {
        let mut i = Instructions::default();
        i.register(1, &Instruction::Constant(Vec2i::splat(1)));

        i.register(
            2,
            &Instruction::Variable(VariableInstruction::Relative {
                vec: Vec2i::splat(2),
                other: 1,
            }),
        );
        assert_eq!(i.constants.get(&2), Some(&Vec2i::splat(3)));

        i.register(
            3,
            &Instruction::Variable(VariableInstruction::Relative {
                vec: Vec2i::splat(1),
                other: 4,
            }),
        );
        assert_eq!(
            i.variables.get(&3),
            Some(&VariableInstruction::Relative {
                vec: Vec2i::splat(1),
                other: 4,
            })
        );
        assert_eq!(i.dependencies.get(&4), Some(&HashSet::from([3])));

        i.register(4, &Instruction::Constant(Vec2i::splat(4)));
        assert_eq!(i.variables.len(), 0);
        assert_eq!(i.dependencies.len(), 0);
        assert_eq!(i.constants.get(&3), Some(&Vec2i::splat(5)));
    }

    #[test]
    fn test_name_to_id() {
        let mut i = Instructions::default();
        let shovel_id_new = i.mint_id("SHOVEL");
        let shovel_id_same = i.mint_id("SHOVEL");
        let other_id = i.mint_id("something");
        assert_eq!(shovel_id_new, shovel_id_same);
        assert_ne!(shovel_id_new, other_id);
    }

    #[test]
    fn test_register_by_name() {
        let mut i = Instructions::default();

        let shovel_id = i.mint_id("SHOVEL");
        let a_id = i.mint_id("A");

        i.register(
            shovel_id,
            &Instruction::Variable(VariableInstruction::Relative {
                vec: Vec2i::splat(0),
                other: a_id,
            }),
        );

        i.register(a_id, &Instruction::Constant(Vec2i::splat(1)));

        assert_eq!(i.constants.get(&shovel_id), Some(&Vec2i::splat(1)));
    }
}
