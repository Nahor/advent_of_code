use std::ops::Sub;

use anyhow::{Result, anyhow};
use pathfinding::directed::astar::astar;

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

    astar(
        &robots,
        |robots_pos| {
            [Direction::U, Direction::D, Direction::L, Direction::R]
                .iter()
                .map(|dir| {
                    let (sx, sy) = match dir {
                        Direction::U => (0, -1),
                        Direction::D => (0, 1),
                        Direction::L => (-1, 0),
                        Direction::R => (1, 0),
                    };
                    robots_pos
                        .iter()
                        .map(|(rx, ry)| {
                            let new_rx = if sx < 0 { rx.sub(1) } else { rx + sx };
                            let new_ry = if sy < 0 { ry.sub(1) } else { ry + sy };
                            if region.data[new_ry as usize][new_rx as usize] != Cell::Wall {
                                (new_rx, new_ry)
                            } else {
                                (*rx, *ry)
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .map(|robots| (robots, 1))
                .collect::<Vec<_>>()
        },
        |robots_pos| estimate(&&shelters, robots_pos),
        |robots| *robots == shelters,
    )
    // .inspect(|(seq, _)| {
    //     let seq_str = seq
    //         .array_windows()
    //         .map(|[prev, next]| crate::get_dir_all(prev, next))
    //         .map(char::from)
    //         .collect::<String>();
    //     eprintln!("astar seq:\t{} - {seq_str}", seq_str.len());
    // })
    .map(|(_, c)| c)
    .ok_or(anyhow!("no solution found"))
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
    #[case(&br#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"#[1..], &[21])]
    fn sample_per_region(#[case] input: &[u8], #[case] expected: &[isize]) {
        let regions = parse(None, input).unwrap();
        let results = regions
            .iter()
            .map(|r| process_region(r))
            .collect::<Result<Vec<_>>>()
            .unwrap();
        assert_eq!(results, expected);
    }

    #[rstest]
    #[case::puzzle_input(&puzzle_input())]
    #[case(&INPUT_SAMPLE[1..])]
    fn compare_base(#[case] input: &[u8]) {
        assert_eq!(
            super::run(None, input).unwrap(),
            crate::part2::run(None, input).unwrap()
        );
    }

    fn puzzle_input() -> Vec<u8> {
        let (_, input) = common::read_input_u8!(None).unwrap();
        input
    }
}
