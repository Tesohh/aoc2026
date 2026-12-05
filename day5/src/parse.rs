use std::str::FromStr;

use crate::button::Button;

fn digit(s: &str, i: usize) -> Result<usize, ()> {
    (s.as_bytes()[i] as char)
        .to_digit(10)
        .map(|x| x as usize)
        .ok_or(())
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "[bksp]" => Ok(Button::Bksp),
            "[oct]" => Ok(Button::Oct),
            s if s.len() == 3 => Ok(Button::Insert(digit(s, 1)?)),
            s if s.len() == 4 => {
                let op = s.as_bytes()[1] as char;
                let n = digit(s, 2)?;
                match op {
                    '*' => Ok(Button::Mul(n)),
                    '/' => Ok(Button::Div(n)),
                    _ => Err(()),
                }
            }
            s if s.len() == 6 => Ok(Button::Replace(digit(s, 1)?, digit(s, 4)?)),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        assert_eq!(("[1]".parse()), Ok(Button::Insert(1)));
        assert_eq!(("[*1]".parse()), Ok(Button::Mul(1)));
        assert_eq!(("[/1]".parse()), Ok(Button::Div(1)));
        assert_eq!(("[1->2]".parse()), Ok(Button::Replace(1, 2)));
        assert_eq!(("[oct]".parse()), Ok(Button::Oct));
        assert_eq!(("[bksp]".parse()), Ok(Button::Bksp));
    }
}
