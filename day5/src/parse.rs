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
        match s.trim_matches(['[', ']']) {
            "bksp" => Ok(Button::Bksp),
            "oct" => Ok(Button::Oct),
            s if s.len() == 1 => Ok(Button::Insert(digit(s, 0)?)),
            s if s.len() == 2 => {
                let op = s.as_bytes()[0] as char;
                let n = digit(s, 1)?;
                match op {
                    '*' => Ok(Button::Mul(n)),
                    '/' => Ok(Button::Div(n)),
                    _ => Err(()),
                }
            }
            s if s.len() == 4 => Ok(Button::Replace(digit(s, 0)?, digit(s, 3)?)),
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
