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
    let mut combined = FxHashMap::default();
    combined.insert(0, String::new());
    let mut last = combined.clone();
    loop {
        let next = last
            .iter()
            .cartesian_product(buttons.iter().copied())
            .map(|((val, seq), button)| (combine(*val, button), seq, button))
            .filter(|(val, _, _)| *val <= 9999 && !combined.contains_key(val))
            .map(|(val, seq, button)| (val, format!("{seq}{button}").to_string()))
            .collect::<FxHashMap<_, _>>();
        if next.is_empty() {
            break;
        }
        combined.extend(next.iter().map(|(k, v)| (*k, v.clone())));
        last = next;
    }

    // let b = b1
    //     .iter()
    //     .chain(b2.iter())
    //     .chain(b3.iter())
    //     .collect::<std::collections::BTreeMap<_, _>>();
    // b.iter().for_each(|(val, seq)| eprintln!("   {val}: {seq}"));

    combined.into_iter().map(|(val, _)| val).sum::<usize>()
    */
    let mut combined = FxHashSet::default();
    combined.insert(0);
    let mut last = combined.clone();
    loop {
        let next = last
            .iter()
            .cartesian_product(buttons.iter().copied())
            .map(|(val, button)| combine(*val, button))
            .filter(|val| *val <= 9999 && !combined.contains(val))
            .collect::<FxHashSet<_>>();
        if next.is_empty() {
            break;
        }
        combined.extend(next.iter());
        last = next;
    }

    combined.into_iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(br#"[9] [*9] [/2] [1->9] [oct] [bksp]"#, 35332647)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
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
