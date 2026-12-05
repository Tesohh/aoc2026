use crate::Button;

#[cfg(test)]
use super::*;

fn program(s: &str) -> Vec<Button> {
    s.split(" ").filter_map(Button::parse).collect()
}

#[test]
fn test_run() {
    assert_eq!(run_program(&[]), 0);
    assert_eq!(run_program(&program("[9] [oct] [bksp]")), 1);
    assert_eq!(run_program(&program("[9] [/2] [/2]")), 2);
    assert_eq!(run_program(&program("[9] [*9] [1->9]")), 89);
    assert_eq!(run_program(&program("[9] [oct] [9]")), 119);
    assert_eq!(run_program(&program("[9] [*9] [oct]")), 121);
}
