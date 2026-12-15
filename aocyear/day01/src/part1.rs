use anyhow::Result;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<u64> {
    let lines = parse(filename, content)?;
    process(lines)
}

pub fn process(lines: Vec<(u64, u64, u64, u64)>) -> Result<u64> {
    let result = lines
        .into_iter()
        .map(|(t1, t2, s, _)| if (t1 + t2) == s { 1 } else { 0 })
        .sum();
    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
0 0 0 0
10 10 20 100
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], 2)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: u64) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    // // Commented out, since this only applies to alternative implementations
    // #[rstest]
    // #[ignore = "the puzzle input runs too slow"]
    // #[case::puzzle_input(&puzzle_input())]
    // #[case(&INPUT_SAMPLE[1..])]
    // fn compare_base(#[case] input: &[u8]) {
    //     assert_eq!(
    //         super::run(None, input).unwrap(),
    //         crate::part1::run(None, input).unwrap()
    //     );
    // }

    // fn puzzle_input() -> Vec<u8> {
    //     let (_, input) = common::read_input_u8!(None).unwrap();
    //     input
    // }
}
