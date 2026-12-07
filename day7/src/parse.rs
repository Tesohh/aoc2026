use aoc::Vec2i;
use itertools::Itertools;

#[derive(Debug, PartialEq)]
pub enum Statement {
    At(String, Vec2i),
    RelativeFrom(String, Vec2i, String),
    Between(String, String, String),
}

fn xy_to_vec(xy: &str) -> Vec2i {
    let (x, y) = xy.split_once(',').expect("x,y to always have a comma");
    Vec2i {
        x: x.parse().expect("x should always parse"),
        y: y.parse().expect("y should always parse"),
    }
}

// stateless parsing which does not normalize, mint new ids...
pub fn parse(input: &aoc::Input) -> Vec<Statement> {
    input
        .lines()
        .map(
            |line| match line.split_whitespace().collect_vec().as_slice() {
                [key, "is", "at", xy] => Statement::At(key.to_string(), xy_to_vec(xy)),
                [key, "is", offset, "from", other] => {
                    Statement::RelativeFrom(key.to_string(), xy_to_vec(offset), other.to_string())
                }
                [key, "is", "between", a, "and", b] => {
                    Statement::Between(key.to_string(), a.to_string(), b.to_string())
                }
                _ => panic!("invalid statement"),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = aoc::Input::from_string("a is at 1,2\nb is -3,4 from a\nc is between a and b");

        assert_eq!(
            parse(&input),
            vec![
                Statement::At("a".into(), Vec2i::new(1, 2)),
                Statement::RelativeFrom("b".into(), Vec2i::new(-3, 4), "a".into()),
                Statement::Between("c".into(), "a".into(), "b".into()),
            ]
        );
    }
}
