use std::collections::HashMap;

use aoc::Vec2i;

#[derive(Clone, Debug)]
pub enum Instruction {
    Constant(Vec2i),
    Relative(Vec2i, String),
    Between(String, String),
}

#[derive(Default)]
pub struct Instructions {
    locations: HashMap<String, Instruction>,
    dependencies: HashMap<String, Vec<String>>,
}

impl Instructions {
    /// returns a Constant if the instruction is resolvable, or the instruction itself otherwise
    fn try_resolve(&self, instruction: Instruction) -> (Instruction, bool) {
        match instruction {
            Instruction::Constant(_) => (instruction, true),
            Instruction::Relative(vec2, ref other_key) => match self.locations.get(other_key) {
                Some(Instruction::Constant(other)) => (Instruction::Constant(vec2 + *other), true),
                _ => (instruction, false),
            },
            Instruction::Between(ref a_key, ref b_key) => {
                match (self.locations.get(a_key), self.locations.get(b_key)) {
                    (Some(Instruction::Constant(a)), Some(Instruction::Constant(b))) => {
                        (Instruction::Constant(*a + *b), true)
                    }
                    _ => (instruction, false),
                }
            }
        }
    }

    pub fn register(&mut self, key: &str, instruction: Instruction) {
        // constant -> add straight away, check if any dependency is resolved
        //   if any is resolved, remove dep from dependencies

        // relative -> check if the other exists
        //   does it exist? convert to constant, and register(key, constant)
        //   does it not exist? add entry to dependencies

        // between -> check if the others exist
        //   do they both exist? convert to constant, and register(key, constant)
        //   do they not? add entry(ies) to dependencies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instructions() {
        let mut i = Instructions::default();
        i.register("A", Instruction::Relative(Vec2i::new(1, 2), "B".into()));
        // i.register("C", Instruction::Between("A".into(), "B".into()));
        i.register("B", Instruction::Constant(Vec2i::new(2, 4)));

        dbg!(i.locations);
        dbg!(i.dependencies);
    }
}
