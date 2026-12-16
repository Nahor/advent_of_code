use std::ops::Range;

use anyhow::Result;
use bstr::{BStr, BString, ByteSlice as _};

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<BString> {
    let (seed, range) = parse(filename, content)?;
    process(seed, range)
}

pub fn process(seed: BString, range: Range<usize>) -> Result<BString> {
    Ok(range.map(|i| get_char_at(seed.as_bstr(), i)).collect())
}

fn get_char_at(seed: &BStr, offset: usize) -> u8 {
    let offset = compute_offset(offset, seed.len());
    seed[offset]
}

fn compute_offset(offset: usize, seed_len: usize) -> usize {
    if offset < seed_len {
        offset
    } else {
        // range "step..=2*step" (aka "step..(2*step+1)"), get copied to
        // (n*(n+1)/2+seed_len)..((n+1)*(n+2)/2+seed_len), aka "triangular numbers + seed_len"
        //
        // so figure out where the offset in the target range was in the
        // source range

        // `(sqrt(8*x+1)-1)/2` is triangular root, i.e the inverse of a triangular number
        let steps = ((8 * (offset - seed_len) + 1).isqrt() - 1) / 2;

        let dest_range_start = steps * (steps + 1) / 2 + seed_len;
        let src_range_end = 2 * steps + 1;
        let prev_offset = src_range_end - (offset - dest_range_start) - 1;
        compute_offset(prev_offset, seed_len)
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
