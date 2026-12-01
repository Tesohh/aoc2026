use std::collections::HashMap;

fn main() {
    let lines = aoc::Input::from_args().lines();
    let mut counts: HashMap<isize, isize> = HashMap::new();

    lines
        .iter()
        .map(|s| s.parse().expect("got unparsable integer"))
        .for_each(|id| {
            counts.entry(id).and_modify(|e| *e += 1).or_insert(0);
        });

    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by_key(|e| -e.1);
    let total: isize = counts.iter().take(3).map(|e| e.0).product();
    println!("part1: {}", total);

    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by_key(|e| e.1);
    let total: isize = counts.iter().take(3).map(|e| e.0).product();
    println!("part2: {}", total);
}
