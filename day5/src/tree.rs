use std::collections::HashMap;

use itertools::Itertools;

use crate::button::Button;

#[derive(PartialEq, Eq, Debug)]
pub struct Buttons(pub HashMap<Button, usize>);

impl Buttons {
    pub fn new(n: usize, buttons: &[Button]) -> Buttons {
        let mut results: HashMap<Button, usize> = HashMap::new();
        for button in buttons {
            let after = button.exec(n);
            results.insert(*button, after);
        }
        Buttons(results)
    }

    pub fn unique_values(&self) -> impl Iterator<Item = usize> {
        self.0.values().cloned().unique().filter(|x| *x <= 9999)
    }
}
