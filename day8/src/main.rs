#[derive(Clone)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

// TODO: maybe we need to "trim" the part before the one we care about to save memory?
// CPU time is also a big problem..
fn part1(mut password: Password) -> String {
    let mut n = 1;
    while password.seed.len() < (password.start + password.length) {
        let new_part: String = password.seed[(n - 1)..(n - 1 + n)].chars().rev().collect();
        password.seed.push_str(&new_part);
        n += 1;
    }

    password.seed[password.start - 1..password.start - 1 + password.length].to_string()
}

fn main() {
    let input = aoc::Input::from_args();
    let mut lines = input.lines();

    let mut next_line = || {
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .to_string()
    };

    let mut password = Password {
        seed: next_line(),
        start: next_line().parse().unwrap(),
        length: next_line().parse().unwrap(),
    };

    println!("part1: {}", part1(password.clone()));
    // password.start += 100000000000000;
    // println!("part1: {}", part1(password));
}
