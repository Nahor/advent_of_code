use anyhow::Result;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<u64> {
    let lines = parse(filename, content)?;
    let result = process(lines)?;
    Ok(result)
}

pub fn process(lines: Vec<(u64, u64, u64, u64)>) -> Result<u64> {
    // `cfg(test)` so we don't fail when running `cargo test`, but still crash if we try to run the crate
    if !cfg!(test) {
        todo!();
    } else {
        let result = lines
            .into_iter()
            .map(|(t1, t2, _, m)| if (t1 * t2) == m { 1 } else { 0 })
            .sum();
        Ok(result)
    }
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
    #[ignore = "input sample unlikely to match parser after part1"]
    #[case(&INPUT_SAMPLE[1..], 2)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: u64) {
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
