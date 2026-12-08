use std::ops::Range;

use anyhow::Result;
use bstr::{BStr, BString, ByteSlice as _};

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<BString> {
    let (password, range) = parse(filename, content)?;
    process(
        password,
        (range.start + 100000000000000)..(range.end + 100000000000000),
    )
}

pub fn process(password: BString, range: Range<usize>) -> Result<BString> {
    Ok(range.map(|i| get_char_at(password.as_bstr(), i)).collect())
}

fn get_char_at(password: &BStr, offset: usize) -> u8 {
    let offset = compute_offset(offset, password.len());
    password[offset]
}

fn compute_offset(offset: usize, password_len: usize) -> usize {
    if offset < password_len {
        offset
    } else {
        // range "step..=2*step" (aka "step..(2*step+1)"), get copied to
        // (n*(n+1)/2+password_len)..((n+1)*(n+2)/2+password_len), aka "triangular numbers + password_len"
        //
        // so figure out where the offset in the target range was in the
        // source range

        // `(sqrt(8*x+1)-1)/2` is triangular root, i.e the inverse of a triangular number
        let steps = ((8 * (offset - password_len) + 1).isqrt() - 1) / 2;

        let dest_range_start = steps * (steps + 1) / 2 + password_len;
        let src_range_end = 2 * steps + 1;
        let prev_offset = src_range_end - (offset - dest_range_start) - 1;
        compute_offset(prev_offset, password_len)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
Seed: abcde
Password start: 60
Password length: 8
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], "edebcaac")] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: &str) {
        assert_eq!(run(None, input).unwrap().as_bstr(), expected);
    }

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], "dceacbed")]
    fn part1_start(#[case] input: &[u8], #[case] expected: &str) {
        // The only difference of part2 is the password start, so the updated
        // algorithm should still work with the original start
        let (password, range) = parse(None, input).unwrap();
        assert_eq!(process(password, range).unwrap().as_bstr(), expected);
    }

    #[rstest]
    #[case(0, 5, 0)]
    #[case(4, 5, 4)]
    #[case(5, 5, 0)]
    #[case(6, 5, 2)]
    #[case(7, 5, 1)]
    #[case(8, 5, 4)]
    fn offset_computation(#[case] offset: usize, #[case] pw_len: usize, #[case] expected: usize) {
        assert_eq!(compute_offset(offset, pw_len), expected);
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
