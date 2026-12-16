use anyhow::Result;

use crate::{Waypoint, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let waypoints = parse(filename, content)?;
    process(&waypoints)
}

pub fn process(waypoints: &[Waypoint]) -> Result<usize> {
    let counts = &mut [0_usize; 6];
    waypoints.iter().for_each(|w| {
        counts[*w as usize] += 1;
    });

    let mut distance = counts[0] * 6;
    let mut last = 6;
    for n in (1..6).rev() {
        if counts[n] == 0 {
            continue;
        }
        distance += n + 6 - last;
        distance += (counts[n] - 1) * 6;
        last = n;
    }

    Ok(distance)
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(b"rybryb", 32)]
    #[case(b"vrvbvg", 33)]
    #[case(b"groovyyoyo", 55)]
    #[case(b"roygbvroygbvroygbv", 103)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    // #[test]
    // fn compare_base() {
    //     assert_eq!(
    //         run(&INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part2::run(&INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     let input = common::read_input_u8!(None).unwrap();
    //     assert_eq!(run(&input).unwrap(), crate::part2::run(&input).unwrap());
    // }
}
