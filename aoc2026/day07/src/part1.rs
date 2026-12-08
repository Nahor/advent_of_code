use anyhow::Result;
use rustc_hash::FxHashMap;
use smartstring::{Compact, SmartString};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(
    mut instructions: FxHashMap<SmartString<Compact>, Vec<Instruction>>,
) -> Result<String> {
    let result = process_node(&mut instructions, "SHOVEL".into());
    Ok(format!("{result:?}").to_string())
}

pub fn process_node(
    instructions: &mut FxHashMap<SmartString<Compact>, Vec<Instruction>>,
    node: SmartString<Compact>,
) -> (i64, i64) {
    let node_instructions = instructions.get(&node).unwrap();

    // For the easy part1, expect unambiguous instructions. This is not true for part2
    assert_eq!(node_instructions.len(), 1);

    let (x, y, replace) = match node_instructions.first().unwrap().clone() {
        Instruction::At { x, y } => (x, y, false),
        Instruction::From { other, dx, dy } => {
            let (x, y) = process_node(instructions, other);
            (x + dx, y + dy, true)
        }
        Instruction::Between { left, right } => {
            let (lx, ly) = process_node(instructions, left);
            let (rx, ry) = process_node(instructions, right);
            ((lx + rx) / 2, (ly + ry) / 2, true)
        }
    };
    if replace {
        let node_instructions = instructions.get_mut(&node).unwrap();
        node_instructions.clear();
        node_instructions.push(Instruction::At { x, y });
    }
    (x, y)
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], "(10185, 13797)")] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: &str) {
        assert_eq!(run(None, input).unwrap().as_str(), expected);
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
