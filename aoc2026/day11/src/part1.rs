use anyhow::Result;

use crate::{Condition, Instruction, Operator, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<isize> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(instructions: Vec<Instruction>) -> Result<isize> {
    //let instructions = crate::optimize(instructions);
    Ok(process_val(2026, &instructions))
}

pub fn process_val(val: isize, instructions: &[Instruction]) -> isize {
    instructions.iter().fold(val, apply)
}

pub fn apply(acc: isize, instruction: &Instruction) -> isize {
    let execute = match instruction.condition {
        Some(Condition::Less(n)) => acc < n,
        Some(Condition::Greater(n)) => acc > n,
        None => true,
    };

    if execute {
        let r = match instruction.op {
            Operator::Add(n) => acc + n,
            Operator::Sub(n) => n - acc,
        };
        r
    } else {
        acc
    }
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
    #[case(&INPUT_SAMPLE[1..], 3545)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: isize) {
        assert_eq!(run(None, input).unwrap(), expected);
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
