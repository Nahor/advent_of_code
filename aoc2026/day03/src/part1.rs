use anyhow::Result;
use common::position::Grid;
use itertools::Itertools;

use crate::{Plot, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let grid = parse(filename, content)?;
    let result = process(grid);
    Ok(result)
}

pub fn process(grid: Grid<Plot>) -> usize {
    (0..(grid.width() - 1))
        .cartesian_product(0..(grid.height() - 1))
        .filter(|(x, y)| unsafe { grid.get_idx_unchecked(y * grid.width() + x) } == Plot::Tree)
        .flat_map(|(x, y)| {
            let max_size = (grid.width() - x).min(grid.height() - y);
            let size_iter = 1..max_size;
            std::iter::repeat((x, y)).zip(size_iter)
        })
        .filter(|((x, y), size)| {
            let tr = y * grid.width() + (x + size);
            let bl = (y + size) * grid.width() + x;
            let br = (y + size) * grid.width() + (x + size);
            unsafe {
                grid.get_idx_unchecked(tr) == Plot::Tree
                    && grid.get_idx_unchecked(bl) == Plot::Tree
                    && grid.get_idx_unchecked(br) == Plot::Tree
            }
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
.#..#
.....
.....
.#..#
.....
"#[1..]
        , 1)]
    #[case(&br#"
.....
.....
.##..
.##..
.....
"#[1..]
        , 1)]
    #[case(&br#"
#.###
.##.#
##.##
.#.#.
.##.#
"#[1..]
        , 1)]
    #[case(&br#"
#..#
.##.
.##.
#..#
"#[1..]
        ,2)]
    #[case(&br#"
#...#
.....
..#.#
.....
#.#.#
"#[1..]
        , 2)]
    #[case(&br#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#[1..]
        , 2)]
    #[case(&br#"
.##..
.##.#
.....
#.##.
..##.
"#[1..]
        , 2)]
    #[case(&br#"
#.#.#
.....
#.#.#
.....
#.#.#
"#[1..]
        , 5)]
    #[case(&br#"
#####
#####
#####
#####
#####
"#[1..]
        , 30)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    // Commented out, since this only applies to alternative implementations
    // #[test]
    // fn compare_base() {
    //     // input sample matches
    //     assert_eq!(
    //         super::run(None, &INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part1::run(None, &INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     // personal sample matches
    //     let (filename, input) = common::read_input_u8!(None).unwrap();
    //     assert_eq!(
    //         super::run(filename.clone(), &input).unwrap(),
    //         crate::part1::run(filename, &input).unwrap()
    //     );
    // }
}
