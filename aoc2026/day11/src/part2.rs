use std::collections::BTreeSet;

use anyhow::Result;

use crate::{Condition, Instruction, NRange, Operator, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<isize> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(instructions: Vec<Instruction>) -> Result<isize> {
    let instructions = crate::optimize(instructions);
    let vals = instructions
        .iter()
        .rev()
        .fold(vec![NRange::from(2026..=2026)], |acc, instruction| {
            reverse_apply_list(acc, instruction)
        });
    Ok(vals.into_iter().map(|r| r.len()).sum::<isize>())
}

fn reverse_apply_list(accs: Vec<NRange>, instruction: &Instruction) -> Vec<NRange> {
    let result = accs
        .into_iter()
        .flat_map(|acc| reverse_apply(acc, instruction).into_iter().flatten())
        .collect::<BTreeSet<_>>();
    merge(result)
}

fn split_on_cond(acc: NRange, condition: Condition) -> Option<NRange> {
    match condition {
        Condition::Less(n) if acc.last() < n => None, // all pass the condition => all must have been executed
        Condition::Less(n) if acc.start() >= n => Some(acc), // all fail the condition => all could have been skipped
        Condition::Less(n) => Some(NRange::from(n..=acc.last())), // partial match => some could have been skipped

        Condition::Greater(n) if acc.start() > n => None, // all pass the condition => all must have been executed
        Condition::Greater(n) if acc.last() <= n => Some(acc), // all fail the condition => all could have been skipped
        Condition::Greater(n) => Some(NRange::from(acc.start()..=n)), // partial match => some could have been skipped
    }
}

fn reverse_apply(acc: NRange, instruction: &Instruction) -> [Option<NRange>; 2] {
    let skipped = instruction
        .condition
        .and_then(|condition| split_on_cond(acc, condition));

    let old_val = match instruction.op {
        Operator::Add(n) => NRange::from((acc.start() - n)..=(acc.last() - n)),
        Operator::Sub(n) => NRange::from((n - acc.last())..=(n - acc.start())),
    };

    // Only keep the part of old_val that matches the condition
    let executed =
        match instruction.condition {
            Some(Condition::Less(n)) => (old_val.start() < n)
                .then(|| NRange::from(old_val.start()..=old_val.last().min(n - 1))),
            Some(Condition::Greater(n)) => (old_val.last() > n)
                .then(|| NRange::from(old_val.start().max(n + 1)..=old_val.last())),
            None => Some(old_val),
        };

    [skipped, executed]
}

fn merge(list: BTreeSet<NRange>) -> Vec<NRange> {
    let mut iter = list.into_iter();
    let Some(first) = iter.next() else {
        return vec![];
    };
    iter.map(Some)
        .chain([None])
        .scan(first, |left, right| {
            let result = match right {
                None => Some(*left),
                Some(right) => {
                    debug_assert!(left.start() + 1 <= right.last()); // because of BTreeSet
                    if left.last() + 1 < right.start() {
                        // no overlap, return what we have so far, and prepare `right` to merge with whatever is left
                        let result = Some(*left);
                        *left = right;
                        result
                    } else {
                        debug_assert!(left.start() <= right.start()); // because of BTreeSet
                        *left = NRange::from(left.start()..=left.last().max(right.last()));
                        None
                    }
                }
            };
            // Another `Some` to let `scan()` know to continue. Inner `Option` is to let `collect()` know if there is an `NRange` or not
            Some(result)
        })
        .flatten() // remove the array
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], 40)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: isize) {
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
    //         crate::part2::run(None, input).unwrap()
    //     );
    // }

    // fn puzzle_input() -> Vec<u8> {
    //     let (_, input) = common::read_input_u8!(None).unwrap();
    //     input
    // }
}
