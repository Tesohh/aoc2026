#[cfg(test)]
use super::*;

#[test]
fn test_run() {
    assert_eq!(run_program(&[]), 0);
    assert_eq!(
        run_program(&[Button::Insert(9), Button::Oct, Button::Bksp]),
        1
    );
    assert_eq!(
        run_program(&[Button::Insert(9), Button::Div(2), Button::Div(2)]),
        2
    );
    assert_eq!(
        run_program(&[Button::Insert(9), Button::Mul(9), Button::Replace(1, 9)]),
        89
    );
    assert_eq!(
        run_program(&[Button::Insert(9), Button::Oct, Button::Insert(9)]),
        119
    );
    assert_eq!(
        run_program(&[Button::Insert(9), Button::Mul(9), Button::Oct]),
        121
    );
}
