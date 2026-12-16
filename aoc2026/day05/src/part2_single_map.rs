use anyhow::Result;
use itertools::Itertools;
use rustc_hash::FxHashMap;

use crate::{Button, IButton, combine, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let buttons = parse(filename, content)?;
    Ok(process(buttons) as usize)
}

pub fn process(buttons: Vec<Button>) -> IButton {
    let mut combined = FxHashMap::default();
    combined.insert(0, 0);
    let mut last_count = 1;
    for i in 0_usize.. {
        let vals = combined
            .iter()
            .filter_map(|(k, v)| if *v == i { Some(*k) } else { None })
            .collect_vec();
        vals.iter()
            .cartesian_product(buttons.iter().copied())
            .map(|(val, button)| combine(*val, button))
            .filter(|val| *val <= 9999)
            .for_each(|val| {
                combined.entry(val).or_insert(i + 1);
            });
        if combined.len() <= last_count {
            break;
        }
        last_count = combined.len();
    }

    combined.into_iter().map(|(val, _)| val).sum()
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

    #[test]
    fn compare_base() {
        // personal sample matches
        let (filename, input) = common::read_input_u8!(None).unwrap();
        assert_eq!(
            super::run(filename.clone(), &input).unwrap(),
            crate::part2::run(filename, &input).unwrap()
        );
    }
}
