// Adding inverted instructions (e.g. if a->b, then add b<-a), then trying to
// resolve from X (top-to-bottom), like in part1.
//
// But that's not enough because if B1=Between(A1, B2) and B2=Between(B1, A2),
// if A1 and A2 are known, B1 is 1/3rd between A1,A2, and B2 is 2/3rd between.
// But instructions won't be able to resolved that.

use anyhow::Result;
use common::gaussian_map::{Gaussian, VarType, VarValue};
use rustc_hash::FxHashMap;
use smartstring::{Compact, SmartString};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(instructions: FxHashMap<SmartString<Compact>, Vec<Instruction>>) -> Result<String> {
    let mut solver = Gaussian::<SmartString<Compact>, _>::new();

    solver.add_variables(["SHOVEL".into(), "X".into()]);

    // Create the equations
    instructions.iter().for_each(|(name, list)| {
        for i in list {
            match i {
                Instruction::At { x, y } => {
                    solver.add_constraint([(name.clone(), 1.0)], &[*x as f64, *y as f64]);
                }
                Instruction::From { other, dx, dy } => {
                    solver.add_constraint(
                        [(name.clone(), 1.0), (other.clone(), -1.0)],
                        &[*dx as f64, *dy as f64],
                    );
                }
                Instruction::Between { left, right } => {
                    solver.add_constraint(
                        [
                            (name.clone(), 1.0),
                            (left.clone(), -0.5),
                            (right.clone(), -0.5),
                        ],
                        &[0.0, 0.0],
                    );
                }
            }
        }
    });

    let solution = solver.solve()?;

    // save_graph(&solution, &instructions);

    let [x, y] = solution.get("X").unwrap().val;
    Ok(format!("{:?}", (x as u64, y as u64)))
}

#[allow(unused)]
fn save_graph(
    solution: &FxHashMap<SmartString<Compact>, VarValue<2>>,
    instructions: &FxHashMap<SmartString<Compact>, Vec<Instruction>>,
) {
    use std::io::Write as _;
    let mut file = std::fs::File::create("graph.dot").unwrap();
    writeln!(
        file,
        r#"graph Grid {{
      layout=neato
      rank=same"#
    )
    .unwrap();
    for (name, val) in solution {
        let color = match val.status {
            VarType::Free => "red",
            VarType::Pivot => "orange",
            VarType::Unique => instructions
                .get(name)
                .and_then(|list| {
                    list.iter()
                        .find(|i| matches!(i, Instruction::At { .. }))
                        .map(|_| "purple")
                })
                .unwrap_or("green"),
        };
        writeln!(
            file,
            r#"    {name} [style=filled,fillcolor={color},pos="{},{}!"]"#,
            val.val[0] / 2000.0,
            val.val[1] / 2000.0
        )
        .unwrap();
    }
    for (name, list) in instructions {
        for instruction in list {
            match instruction {
                Instruction::At { .. } => (),
                Instruction::From { other, .. } => {
                    writeln!(file, "  {name} -- {other}").unwrap();
                }
                Instruction::Between { left, right } => {
                    writeln!(file, "  {name} -- {left}").unwrap();
                    writeln!(file, "  {name} -- {right}").unwrap();
                }
            };
        }
    }
    writeln!(file, r#"}}"#).unwrap();
}

#[cfg(test)]
mod test {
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
