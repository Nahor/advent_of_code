use std::collections::VecDeque;

use anyhow::Result;
use rustc_hash::FxHashSet;

use crate::{Button, IButton, combine, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let buttons = parse(filename, content)?;
    Ok(process(buttons) as usize)
}

pub fn process(buttons: Vec<Button>) -> IButton {
    let mut found = FxHashSet::default();
    found.insert(0);
    let mut pending = VecDeque::from([0]);
    for _ in 0..3 {
        let mut len = pending.len();
        while len > 0
            && let Some(v) = pending.pop_front()
        {
            buttons
                .iter()
                .copied()
                .map(|button| combine(v, button))
                .filter(|val| *val <= 9999 && found.insert(*val))
                .for_each(|val| {
                    pending.push_back(val);
                });
            len -= 1;
        }
    }

    found.into_iter().sum()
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

    #[test]
    fn compare_base() {
        // personal sample matches
        let (filename, input) = common::read_input_u8!(None).unwrap();
        assert_eq!(
            super::run(filename.clone(), &input).unwrap(),
            crate::part1::run(filename, &input).unwrap()
        );
    }
}
