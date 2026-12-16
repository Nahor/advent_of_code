use anyhow::Result;
use itertools::Itertools;
use rustc_hash::FxHashSet;

use crate::{Button, IButton, combine, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let buttons = parse(filename, content)?;
    Ok(process(buttons) as usize)
}

pub fn process(buttons: Vec<Button>) -> IButton {
    /*
        let b1 = buttons
            .iter()
            .copied()
            .map(|button| (combine(0, button), button))
            .filter(|(val, _)| *val != 0)
            .map(|(val, button)| (val, button.to_string()))
            .collect::<rustc_hash::FxHashMap<_, _>>();
        let b2 = b1
            .iter()
            .cartesian_product(buttons.iter().copied())
            .map(|((val, seq), button)| (combine(*val, button), seq, button))
            .filter(|(val, _, _)| *val != 0 && !b1.contains_key(val))
            .map(|(val, seq, button)| (val, format!("{seq}{button}").to_string()))
            .collect::<rustc_hash::FxHashMap<_, _>>();
        let b3 = b2
            .iter()
            .cartesian_product(buttons.iter().copied())
            .map(|((val, seq), button)| (combine(*val, button), seq, button))
            .filter(|(val, _, _)| *val != 0 && !b1.contains_key(val) && !b2.contains_key(val))
            .map(|(val, seq, button)| (val, format!("{seq}{button}").to_string()))
            .collect::<rustc_hash::FxHashMap<_, _>>();

        // let b = b1
        //     .iter()
        //     .chain(b2.iter())
        //     .chain(b3.iter())
        //     .collect::<std::collections::BTreeMap<_, _>>();
        // b.iter().for_each(|(val, seq)| eprintln!("   {val}: {seq}"));

        b1.into_iter().map(|(val, _)| val).sum::<IButton>()
            + b2.into_iter().map(|(val, _)| val).sum::<IButton>()
            + b3.into_iter().map(|(val, _)| val).sum::<IButton>()
    */

    let b1 = buttons
        .iter()
        .copied()
        .map(|button| combine(0, button))
        .filter(|val| *val != 0)
        .collect::<FxHashSet<_>>();
    let b2 = b1
        .iter()
        .cartesian_product(buttons.iter().copied())
        .map(|(val, button)| combine(*val, button))
        .filter(|val| *val != 0 && !b1.contains(val))
        .collect::<FxHashSet<_>>();
    let b3 = b2
        .iter()
        .cartesian_product(buttons.iter().copied())
        .map(|(val, button)| combine(*val, button))
        .filter(|val| *val != 0 && !b1.contains(val) && !b2.contains(val))
        .collect::<FxHashSet<_>>();

    b1.into_iter().sum::<IButton>()
        + b2.into_iter().sum::<IButton>()
        + b3.into_iter().sum::<IButton>()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(br#"[9] [*9] [/2] [1->9] [oct] [bksp]"#, 4268)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    fn compute(sequence: &[Button]) -> IButton {
        sequence
            .iter()
            .copied()
            .fold(0, |value, button| combine(value, button))
    }

    #[rstest]
    #[case(b"", 0)]
    #[case(b"[9][oct][bksp]", 1)]
    #[case(b"[9][/2][/2]", 2)]
    #[case(b"[9][/2]", 4)]
    #[case(b"[9][oct][/2]", 5)]
    #[case(b"[9][*9][bksp]", 8)]
    #[case(b"[9]", 9)]
    #[case(b"[9][oct]", 11)]
    #[case(b"[9][oct][oct]", 13)]
    #[case(b"[9][/2][*9]", 36)]
    #[case(b"[9][*9][/2]", 40)]
    #[case(b"[9][9][/2]", 49)]
    #[case(b"[9][*9]", 81)]
    #[case(b"[9][*9][1->9]", 89)]
    #[case(b"[9][9]", 99)]
    #[case(b"[9][oct][9]", 119)]
    #[case(b"[9][*9][oct]", 121)]
    #[case(b"[9][9][oct]", 143)]
    #[case(b"[9][*9][*9]", 729)]
    #[case(b"[9][*9][9]", 819)]
    #[case(b"[9][9][*9]", 891)]
    #[case(b"[9][9][9]", 999)]
    fn individuals(#[case] input: &[u8], #[case] expected: IButton) {
        let buttons = parse(None, input).unwrap();
        assert_eq!(compute(&buttons), expected);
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
