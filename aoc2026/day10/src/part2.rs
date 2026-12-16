use std::{collections::BinaryHeap, ops::Sub};

use anyhow::Result;
use rustc_hash::FxHashMap;

use crate::{Cell, Direction, Region, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<isize> {
    let regions = parse(filename, content)?;
    process(regions)
}

pub fn process(regions: Vec<Region>) -> Result<isize> {
    Ok(regions
        .iter()
        .map(|r| process_region(r))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .product())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RobotPos {
    estimate: isize,
    robots: Vec<(isize, isize)>,
}
impl Ord for RobotPos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.estimate.cmp(&other.estimate).reverse()
    }
}
impl PartialOrd for RobotPos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub fn process_region(region: &Region) -> Result<isize> {
    let robots = region
        .data
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, cell)| {
                if *cell == Cell::Robot {
                    Some((x as isize, y as isize))
                } else {
                    None
                }
            })
        })
        .collect::<Vec<_>>();
    let shelters = region
        .data
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, cell)| {
                if *cell == Cell::Shelter {
                    Some((x as isize, y as isize))
                } else {
                    None
                }
            })
        })
        .collect::<Vec<_>>();

    let mut visited = FxHashMap::default();
    visited.insert(robots.clone(), (robots.clone(), 0));

    let mut queue = BinaryHeap::from([RobotPos {
        estimate: estimate(&shelters, &robots),
        robots,
    }]);

    while let Some(robot_pos) = queue.pop() {
        for dir in [Direction::U, Direction::D, Direction::L, Direction::R] {
            let (sx, sy) = match dir {
                Direction::U => (0, -1),
                Direction::D => (0, 1),
                Direction::L => (-1, 0),
                Direction::R => (1, 0),
            };
            let new_robots = robot_pos
                .robots
                .iter()
                .copied()
                .map(|(rx, ry)| {
                    let new_rx = if sx < 0 { rx.sub(1) } else { rx + sx };
                    let new_ry = if sy < 0 { ry.sub(1) } else { ry + sy };
                    if region.data[new_ry as usize][new_rx as usize] != Cell::Wall {
                        (new_rx, new_ry)
                    } else {
                        (rx, ry)
                    }
                })
                .collect::<Vec<_>>();

            let new_cost = visited.get(&robot_pos.robots).unwrap().1 + 1;

            if new_robots == shelters {
                // let seq = get_dir_seq(&robot_pos.robots, &new_robots, &visited);
                // println!("mine seq:\t{} - {seq}", seq.len());
                return Ok(new_cost);
            }

            let entry = visited
                .entry(new_robots.clone())
                .or_insert((vec![], isize::MAX));
            if entry.1 > new_cost {
                *entry = (robot_pos.robots.clone(), new_cost);
                queue.push(RobotPos {
                    estimate: new_cost + estimate(&shelters, &new_robots),
                    robots: new_robots,
                });
            }
        }
    }

    unreachable!("no solution found");
}

fn estimate(shelters: &[(isize, isize)], robots: &[(isize, isize)]) -> isize {
    robots
        .iter()
        .copied()
        .map(|(rx, ry)| {
            shelters
                .iter()
                .copied()
                .map(|(sx, sy)| (sx - rx).abs() + (sy - ry).abs())
                .min()
                .unwrap()
        })
        .max()
        .unwrap()
}

pub fn get_dir_seq(
    prev: &Vec<(isize, isize)>,
    end: &Vec<(isize, isize)>,
    mapping: &FxHashMap<Vec<(isize, isize)>, (Vec<(isize, isize)>, isize)>,
) -> String {
    std::iter::successors(Some((prev, end)), |(next_, _)| {
        mapping
            .get(*next_)
            .and_then(|(prev_, _)| (prev_ != *next_).then_some((prev_, *next_)))
    })
    .map(|(prev, next)| crate::get_dir_all(prev, next))
    .map(char::from)
    .collect::<String>()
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
    #[case(&INPUT_SAMPLE[1..], &[21, 16, 34])]
    fn sample_per_region(#[case] input: &[u8], #[case] expected: &[isize]) {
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
