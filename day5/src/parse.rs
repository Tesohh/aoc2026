use crate::button::Button;

impl Button {
    pub fn parse(s: &str) -> Option<Button> {
        match s {
            "[bksp]" => Some(Button::Bksp),
            "[oct]" => Some(Button::Oct),
            s if s.len() == 3 => Some(Button::Insert(
                (s.as_bytes()[1] as char).to_digit(10).unwrap() as usize,
            )),
            s if s.len() == 4 => {
                let op = s.as_bytes()[1] as char;
                let n = (s.as_bytes()[2] as char).to_digit(10).unwrap() as usize;
                if op == '*' {
                    Some(Button::Mul(n))
                } else if op == '/' {
                    Some(Button::Div(n))
                } else {
                    None
                }
            }
            s if s.len() == 6 => Some(Button::Replace(
                (s.as_bytes()[1] as char).to_digit(10).unwrap() as usize,
                (s.as_bytes()[4] as char).to_digit(10).unwrap() as usize,
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        assert_eq!(Button::parse("[1]"), Some(Button::Insert(1)));
        assert_eq!(Button::parse("[*1]"), Some(Button::Mul(1)));
        assert_eq!(Button::parse("[/1]"), Some(Button::Div(1)));
        assert_eq!(Button::parse("[1->2]"), Some(Button::Replace(1, 2)));
        assert_eq!(Button::parse("[oct]"), Some(Button::Oct));
        assert_eq!(Button::parse("[bksp]"), Some(Button::Bksp));
    }
}
