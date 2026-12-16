use anyhow::Result;

use crate::{Waypoint, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<isize> {
    let waypoints = parse(filename, content)?;

    let mut current = Waypoint::Red;
    let mut distance = 0;
    for next in waypoints {
        distance += current.next(next);
    }
    Ok(distance)
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(b"obbvb", 16)]
    #[case(b"roygbv", 11)]
    #[case(b"vbgyor", 30)]
    #[case(b"vvvvvv", 35)]
    fn sample(#[case] input: &[u8], #[case] expected: isize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    // #[test]
    // fn compare_base() {
    //     assert_eq!(
    //         run(&INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part1::run(&INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     let input = common::read_input_u8!(None).unwrap();
    //     assert_eq!(run(&input).unwrap(), crate::part1::run(&input).unwrap());
    // }
}
