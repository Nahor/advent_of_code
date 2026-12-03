use anyhow::Result;
use common::position::Grid;
use common::position::Position;
use itertools::Itertools;

use crate::{Plot, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let lines = parse(filename, content)?;
    let result = process(lines);
    Ok(result)
}

fn is_tree(grid: &Grid<Plot>, x: usize, y: usize) -> bool {
    grid.get(Position { x, y })
        .is_some_and(|plot| plot == Plot::Tree)
}

pub fn process(grid: Grid<Plot>) -> usize {
    (0..(grid.height() - 1))
        .cartesian_product(0..(grid.width() - 1))
        .filter(|(y, x)| is_tree(&grid, *x, *y))
        .flat_map(|(y0, x0)| {
            // we have the "top-left" point, get a "top-right"
            (y0..grid.height())
                .cartesian_product((x0 + 1)..grid.width())
                .filter(|(y, x)| is_tree(&grid, *x, *y))
                .map(move |(y1, x1)| ((x0, y0), (x1, y1)))
        })
        .filter(|((x0, y0), (x1, y1))| {
            // compute where the other two corners are
            let dx = x1 - x0;
            let dy = y1 - y0;

            // check to avoid underflow of "x-dy"
            // x1>dy since x1>x0 by construction
            if *x0 < dy {
                return false;
            }

            let (x2, y2) = (x0 - dy, y0 + dx);
            let (x3, y3) = (x1 - dy, y1 + dx);

            // check those corners exist
            is_tree(&grid, x2, y2) && is_tree(&grid, x3, y3)
        })
        .count()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(&br#"
#...#
.....
.....
.....
#...#
"#[1..]
        , 1)]
    #[case(&br#"
.#...
....#
.....
#....
...#.
"#[1..]
        , 1)]
    #[case(&br#"
..#..
.....
#...#
.....
..#..
"#[1..]
        , 1)]
    #[case(&br#"
...#...
.......
.......
#.....#
.......
.......
...#...
"#[1..]
        , 1)]
    #[case(&br#"
....#..
.......
#......
.......
......#
.......
..#....
"#[1..]
        , 1)]
    #[case(&br#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#[1..]
        , 6)]
    #[case(&br#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#[1..]
        , 6)]
    #[case(&br#"
#.###
.##.#
##.##
.#.#.
.##.#
"#[1..]
        , 5)]
    #[case(&br#"
#######
#######
#######
#######
#######
#######
#######
"#[1..]
        , 196)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    #[test]
    fn compare_base() {
        // personal sample matches
        let (filename, input) = common::read_input_u8!(None).unwrap();
        assert_eq!(
            super::run(filename.clone(), &input).unwrap(),
            crate::part2::run(filename, &input).unwrap()
        );
    }
}
