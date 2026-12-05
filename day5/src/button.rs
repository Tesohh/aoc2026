use std::fmt::Display;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Insert(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Insert(a) => write!(f, "[{a}]"),
            Self::Mul(a) => write!(f, "[*{a}]"),
            Self::Div(a) => write!(f, "[/{a}]"),
            Self::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Self::Oct => write!(f, "[oct]"),
            Self::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Button {
    pub fn exec(self, n: usize) -> usize {
        match self {
            Button::Insert(a) => n * 10 + a,
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Replace(a, b) => replace_digits(n, a, b),
            Button::Oct => to_octal(n),
            Button::Bksp => n / 10,
        }
    }
}

fn to_digits_rev(mut n: usize, radix: usize) -> Vec<usize> {
    if n == 0 {
        return vec![0];
    }

    let mut digits = vec![];
    while n > 0 {
        digits.push(n % radix);
        n /= radix;
    }
    digits
}

fn replace_digits(n: usize, a: usize, b: usize) -> usize {
    to_digits_rev(n, 10)
        .iter()
        .rev()
        .map(|&digit| if digit == a { b } else { digit })
        .fold(0, |acc, digit| acc * 10 + digit)
}

fn to_octal(n: usize) -> usize {
    to_digits_rev(n, 8)
        .iter()
        .rev()
        .fold(0, |acc, digit| acc * 10 + digit)
}
