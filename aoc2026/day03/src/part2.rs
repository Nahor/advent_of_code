use anyhow::Result;
use common::position::{Grid, Position};
use itertools::Itertools;

use crate::{Plot, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let lines = parse(filename, content)?;
    let result = process(lines);
    Ok(result)
}

pub fn process(grid: Grid<Plot>) -> usize {
    // - Need to handle only up to a quarter-turn
    // - Rotate around top-left corder
    // - Rotate from -45 to +45 degree. This way, the range of the rotation is contiguous.
    //   With a 0-90, 45 might be block, but 0 and 89 might both work
    // - Don't need to have constant side length, we can just "rotate" by scanning lines, i.e
    //   top-right only goes up/down, bottom-left goes right/left, bottom-right goes diagonal:
    //        x
    //    x---o
    //    |   .
    //    |   |
    //    |   |x
    //   .ox--o
    //       .
    // - The max neg rotation is limited by the top and right borders
    //   The max pos rotation is limited by the bottom and left borders
    // eprintln!("processing\n{grid:?}");
    (0_isize..(grid.height_isz() - 1))
        .cartesian_product(0_isize..(grid.width_isz() - 1)) // top-left corner of a square
        .map(|(y, x)| (x, y)) // `cartesian_product` iterates over the 2nd iterator first so make it x, then swap the two to have X as the first in the tuple
        .filter(|(x, y)| {
            let plot = unsafe { grid.get_idx_unchecked_isz(y * grid.width_isz() + x) };
            // eprintln!(
            //     "trying grid {}x{}, pos: {}x{}: {:?} => {}",
            //     grid.width(),
            //     grid.height(),
            //     x,
            //     y,
            //     plot,
            //     plot == Plot::Tree
            // );

            plot == Plot::Tree
        })
        .flat_map(|(x, y)| {
            // Compute the max base line side length (rotation 0 degree)
            let max_size = (grid.width_isz() - x).min(grid.height_isz() - y);
            let size_iter = 1..max_size;
            // eprintln!("size: {size_iter:?}");
            std::iter::repeat((x, y)).zip(size_iter)
        })
        .flat_map(|((x, y), size)| {
            // Compute the range of the rotation
            // - "size" is the 45 degree
            // - "y" is top border
            // - "grid.width()-(x+size)-1" is the right border
            //   - "-1" because this is for the lower bound which is inclusive
            let neg_rot = size.min(y).min(grid.width_isz() - (x + size) - 1);
            let pos_rot = size.min(x + 1).min(grid.height_isz() - (y + size));
            let rot_iter = (-neg_rot)..pos_rot;
            // eprintln!(
            //     "  size: {size} => rot: {rot_iter:?}  [ {}, {}, {} ]..[ {}, {}, {} ]",
            //     -size,
            //     -y,
            //     (x + size) - grid.width_isz() + 1,
            //     size,
            //     x + 1,
            //     grid.height_isz() - (y + size)
            // );
            std::iter::repeat((x, y, size)).zip(rot_iter)
        })
        // .inspect(|((x, y, size), rot)| {
        //     eprintln!(
        //         "    trying grid {}x{}, pos: {}x{}-{}x{}, size: {}, rot: {}",
        //         grid.width(),
        //         grid.height(),
        //         x,
        //         y,
        //         (x + size - rot),
        //         (y + size + rot),
        //         size,
        //         rot
        //     );
        // })
        // .inspect(|((x, y, size), rot)| {
        //     let mut tmp = Grid::new(
        //         vec![Plot::Ground; grid.width() * grid.height()],
        //         grid.width(),
        //         grid.height(),
        //     );
        //     let mut set_tree = |x, y| {
        //         if let Some(plot) = tmp.get_mut(Position {
        //             x: x as usize,
        //             y: y as usize,
        //         }) {
        //             *plot = Plot::Tree;
        //         };
        //     };
        //     set_tree(*x, *y);
        //     set_tree(*x + size, *y + rot);
        //     set_tree(*x - rot, *y + size);
        //     set_tree(*x + size - rot, *y + size + rot);
        //     eprintln!("{tmp:?}");
        // })
        .filter(|((x, y, size), rot)| {
            let tr = (y + rot) * grid.width_isz() + (x + size);
            let bl = (y + size) * grid.width_isz() + (x - rot);
            let br = (y + size + rot) * grid.width_isz() + (x + size - rot);
            unsafe {
                grid.get_idx_unchecked_isz(tr) == Plot::Tree
                    && grid.get_idx_unchecked_isz(bl) == Plot::Tree
                    && grid.get_idx_unchecked_isz(br) == Plot::Tree
            }
        })
        // .inspect(|((x, y, size), rot)| {
        //     let mut tmp = Grid::new(
        //         vec![Plot::Ground; grid.width() * grid.height()],
        //         grid.width(),
        //         grid.height(),
        //     );
        //     let mut set_tree = |x, y| {
        //         if let Some(plot) = tmp.get_mut(Position {
        //             x: x as usize,
        //             y: y as usize,
        //         }) {
        //             *plot = Plot::Tree;
        //         };
        //     };
        //     set_tree(*x, *y);
        //     set_tree(*x + size, *y + rot);
        //     set_tree(*x - rot, *y + size);
        //     set_tree(*x + size - rot, *y + size + rot);
        //     eprintln!("{tmp:?}");
        // })
        // .inspect(|_| {
        //     eprintln!("    =>ok");
        // })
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

    // Commented out, since this only applies to alternative implementations
    // #[test]
    // #[ignore = "input sample unlikely to match parser after part1"]
    // fn compare_base() {
    //     // input sample matches
    //     assert_eq!(
    //         super::run(None, &INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part2::run(None, &INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     // personal sample matches
    //     let (filename, input) = common::read_input_u8!(None).unwrap();
    //     assert_eq!(
    //         super::run(filename.clone(), &input).unwrap(),
    //         crate::part2::run(filename, &input).unwrap()
    //     );
    // }
}
