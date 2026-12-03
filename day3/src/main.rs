use aoc::{Grid, GridExt, Vec2i, Vec2u};

fn check_square(grid: &Grid<bool>, tl: Vec2u, tr: Vec2u) -> bool {
    let distance: Vec2i = (tr - tl).try_into().unwrap();

    let tr: Vec2i = tr.try_into().unwrap();
    let br = tr + Vec2i::new(-distance.y, distance.x); // rotates tl->tr by 90 deg 
    let bl = br - distance;

    [tr, bl, br]
        .iter()
        .all(|&corner| grid.safe_at(corner) == Some(&true))
}

fn part1(grid: &Grid<bool>) -> usize {
    let mut squares = 0;

    for tl in grid.coords().filter(|&tl| *grid.at(tl)) {
        for col_tr in (tl.x + 1)..grid.width() {
            if check_square(grid, tl, Vec2u::new(col_tr, tl.y)) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(grid: &Grid<bool>) -> usize {
    let mut squares = 0;

    for tl in grid.coords().filter(|&tl| *grid.at(tl)) {
        for row_tr in tl.y..grid.height() {
            for col_tr in (tl.x + 1)..grid.width() {
                if check_square(grid, tl, Vec2u::new(col_tr, row_tr)) {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn parse(input: &aoc::Input) -> Grid<bool> {
    input
        .char_grid()
        .iter()
        .map(|row| row.iter().map(|&cell| cell == '#').collect())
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
    }

    #[test]
    fn test_skewed_squares() {
        let grid = parse(&aoc::Input::from_string(
            ".#...\n....#\n.....\n#....\n...#.",
        ));
        assert!(check_square(&grid, Vec2u::new(1, 0), Vec2u::new(4, 1)));
    }
}
