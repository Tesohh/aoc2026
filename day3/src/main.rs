use aoc::{Grid, GridExt, Vec2i, Vec2u};

fn check_square(grid: &Grid<bool>, tl: Vec2u, tr: Vec2u) -> bool {
    let cell_tr = grid.safe_at(tr);
    if cell_tr != Some(&true) {
        return false;
    }

    // found top right corner, measure distance
    let distance = tr - tl;

    let br = Vec2i {
        x: tr.x as isize,
        y: tr.y as isize,
    } + Vec2i {
        x: -(distance.y as isize),
        y: (distance.x as isize),
    };

    let bl = br
        + Vec2i {
            x: -(distance.x as isize),
            y: -(distance.y as isize),
        };

    // check other corners
    let dirs = vec![br, bl];

    for dir in dirs {
        let cell = grid.safe_at(dir);
        if cell != Some(&true) {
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
    let mut squares = 0;

    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let cell = grid.at(Vec2u { x: col, y: row });

            if !cell {
                continue;
            }

            for row_tr in (row)..grid.height() {
                for col_tr in (col + 1)..grid.width() {
                    if check_square(
                        grid,
                        Vec2u { x: col, y: row },
                        Vec2u {
                            x: col_tr,
                            y: row_tr,
                        },
                    ) {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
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

    #[test]
    fn test_skewed_squares() {
        let grid = parse(&aoc::Input::from_string(
            ".#...\n....#\n.....\n#....\n...#.",
        ));
        assert!(check_square(
            &grid,
            Vec2u { x: 1, y: 0 },
            Vec2u { x: 4, y: 1 }
        ));
    }
}
