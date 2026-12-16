use std::collections::VecDeque;

use anyhow::Result;

use crate::{Cell, Region, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let regions = parse(filename, content)?;
    process(regions)
}

pub fn process(regions: Vec<Region>) -> Result<usize> {
    Ok(regions
        .iter()
        .map(|r| process_region(r))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .product())
}

pub fn process_region(region: &Region) -> Result<usize> {
    let robots = region
        .data
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, cell)| {
                if *cell == Cell::Robot {
                    Some((x, y))
                } else {
                    None
                }
            })
        })
        .collect::<Vec<_>>();

    Ok(robots
        .into_iter()
        .map(|robot| process_robot(region, robot))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .sum())
}

pub fn process_robot(region: &Region, robot: (usize, usize)) -> Result<usize> {
    let mut visited = Vec::with_capacity(region.width * region.height);

    let mut queue = VecDeque::from([(0, robot)]);
    while let Some((visited_len, (x, y))) = queue.pop_back() {
        visited.truncate(visited_len);

        if region.data[y][x] == Cell::Shelter {
            return Ok(visited.len());
        }

        visited.push((x, y));
        // Note: we don't need the boundary checks since the regions are surrounded by walls
        if region.data[y][x - 1] != Cell::Wall
            && visited.iter().find(|p| **p == (x - 1, y)).is_none()
        {
            queue.push_back((visited.len(), (x - 1, y)));
        }
        if region.data[y - 1][x] != Cell::Wall
            && visited.iter().find(|p| **p == (x, y - 1)).is_none()
        {
            queue.push_back((visited.len(), (x, y - 1)));
        }
        if region.data[y][x + 1] != Cell::Wall
            && visited.iter().find(|p| **p == (x + 1, y)).is_none()
        {
            queue.push_back((visited.len(), (x + 1, y)));
        }
        if region.data[y + 1][x] != Cell::Wall
            && visited.iter().find(|p| **p == (x, y + 1)).is_none()
        {
            queue.push_back((visited.len(), (x, y + 1)));
        }
    }

    unreachable!("no solution found");
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], 48384)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], &[28, 36, 48])] // slicing to remove leading \n, used for convenient formatting
    fn sample_per_region(#[case] input: &[u8], #[case] expected: &[usize]) {
        let regions = parse(None, input).unwrap();
        let results = regions
            .iter()
            .map(|r| process_region(r))
            .collect::<Result<Vec<_>>>()
            .unwrap();
        assert_eq!(results, expected);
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
