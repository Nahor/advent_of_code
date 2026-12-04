use std::iter::repeat;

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
    // SAFETY: caller must ensure x,y are within the grid bounds
    unsafe { grid.get_idx_unchecked(Position { x, y }.to_index(grid.width())) == Plot::Tree }
}

pub fn process(grid: Grid<Plot>) -> usize {
    let grid_width = grid.width();
    let grid_height = grid.height();
    (0..(grid_height - 1))
        .cartesian_product(0..(grid_width - 1))
        .filter(|(y, x)| is_tree(&grid, *x, *y))
        .flat_map(|(y0, x0)| {
            // we have the "top-left" point, get a "top-right"

            // limit the range since we want:
            //    x2 >= 0
            // => x0 - dy >= 0
            // => x0 - (y1 - y0) >= 0
            // => x0 + y0 >= y1
            let max_y1 = (x0 + y0).min(grid_height);
            (y0..=max_y1)
                .flat_map(move |y1| {
                    // limit the range since we want:
                    //    y3 < grid_height
                    // => y1 + dx < grid_height
                    // => y1 + (x1 - x0) < grid_height
                    // => x1 < grid_height + x0 - y1
                    let max_x1 = (grid_height + x0 - y1).min(grid_height);
                    repeat(y1).zip((x0 + 1)..max_x1)
                })
                .filter(|(y, x)| is_tree(&grid, *x, *y))
                .map(move |(y1, x1)| ((x0, y0), (x1, y1)))
        })
        .filter(|((x0, y0), (x1, y1))| {
            // compute where the other two corners are
            let dx = x1 - x0;
            let dy = y1 - y0;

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
