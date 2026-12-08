use std::ops::Range;

use anyhow::Result;
use bstr::BString;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<BString> {
    let (password, range) = parse(filename, content)?;
    process(password, range)
}

pub fn process(password: BString, range: Range<usize>) -> Result<BString> {
    let mut generated_pw = password;
    for step in 0.. {
        let extent = BString::from(&generated_pw[step..(step + step + 1)]);
        generated_pw.extend(extent.iter().rev());
        eprintln!("{generated_pw}");
        if generated_pw.len() > range.end {
            break;
        }
    }
    Ok(BString::from(&generated_pw[range]))
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    use bstr::ByteSlice as _;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
Seed: abcde
Password start: 60
Password length: 8
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], "dceacbed")] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: &str) {
        assert_eq!(run(None, input).unwrap().as_bstr(), expected);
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
