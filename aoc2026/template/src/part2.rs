use anyhow::Result;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<u64> {
    let lines = parse(filename, content)?;
    process(lines)
}

pub fn process<T>(_lines: T) -> Result<u64> {
    // function is a generic just so we don't have to update the parameter
    // when updating the parser. Should be non-generic when implementing
    // the function to avoid a `where` clause
    todo!();
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
input sample
"#;
    // cspell:enable

    #[rstest]
    #[ignore = "input sample unlikely to match parser after part1"]
    #[case(&INPUT_SAMPLE[1..], 0)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: u64) {
        assert_eq!(run(None, input).unwrap(), expected);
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
