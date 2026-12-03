use aoc::{Grid, GridExt, Vec2u};

// TODO: generalize to take tl and tr, and get a vector distance
fn check_square(grid: &Grid<bool>, tl: Vec2u, tr: Vec2u) -> bool {
    let cell_tr = grid.safe_at(Vec2u { x: tr.x, y: tl.y });
    if cell_tr != Some(&true) {
        return false;
    }

    // found top right corner, measure distance
    let distance = tr.x - tl.x;

    // check other corners
    let dirs = vec![
        Vec2u {
            // bottom right
            x: tr.x,
            y: tl.y + distance,
        },
        Vec2u {
            // bottom left
            x: tr.x - distance,
            y: tl.y + distance,
        },
    ];

    for dir in dirs {
        let cell_br = grid.safe_at(dir);
        if cell_br != Some(&true) {
            return false;
        }
    }

    true
}

fn part1(grid: &Grid<bool>) -> usize {
    let mut squares = 0;

    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let cell = grid.at(Vec2u { x: col, y: row });

            if !cell {
                continue;
            }

            for col_tr in (col + 1)..grid.width() {
                if check_square(grid, Vec2u { x: col, y: row }, Vec2u { x: col_tr, y: row }) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(grid: &Grid<bool>) -> usize {
    0
}

fn parse(input: &aoc::Input) -> aoc::Grid<bool> {
    input
        .char_grid()
        .iter()
        .map(|row| row.iter().map(|cell| *cell == '#').collect())
        .collect()
}

fn main() {
    let grid = parse(&aoc::Input::from_args());

    println!("part1: {}", part1(&grid));
    println!("part2: {}", part2(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples_part1() {
        let grid = parse(&aoc::Input::from_string(
            "#...#\n.....\n.....\n.....\n#...#",
        ));
        assert_eq!(part1(&grid), 1);

        let grid = parse(&aoc::Input::from_string(
            ".#..#\n.....\n.....\n.#..#\n.....",
        ));
        assert_eq!(part1(&grid), 1);

        let grid = parse(&aoc::Input::from_string(
            ".....\n.....\n.##..\n.##..\n.....",
        ));
        assert_eq!(part1(&grid), 1);

        let grid = parse(&aoc::Input::from_string(
            ".....\n.....\n.##..\n.##..\n.....",
        ));
        assert_eq!(part1(&grid), 1);
    }
}
