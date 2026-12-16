// Adding inverted instructions (e.g. if a->b, then add b<-a), then trying to
// resolve from X (top-to-bottom), like in part1.
//
// But that's not enough because if B1=Between(A1, B2) and B2=Between(B1, A2),
// if A1 and A2 are known, B1 is 1/3rd between A1,A2, and B2 is 2/3rd between.
// But instructions won't be able to resolved that.

use anyhow::{Result, anyhow};
use rustc_hash::{FxHashMap, FxHashSet};
use smartstring::{Compact, SmartString};
use z3::{
    Config, SatResult,
    ast::{Bool, Real},
    with_z3_config,
};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(instructions: FxHashMap<SmartString<Compact>, Vec<Instruction>>) -> Result<String> {
    let mut cfg = Config::new();
    cfg.set_proof_generation(false);
    with_z3_config(&cfg, || {
        // let solver = z3::Solver::new();
        let solver = z3::Optimize::new();

        // Get all the names (not all names are keys)
        let mut names = FxHashSet::from_iter(instructions.keys().cloned());
        instructions.values().for_each(|list| {
            list.iter().for_each(|i| match i {
                Instruction::At { .. } => (),
                Instruction::From { other, .. } => {
                    names.insert(other.clone());
                }
                Instruction::Between { left, right } => {
                    names.insert(left.clone());
                    names.insert(right.clone());
                }
            });
        });

        // Create the variables
        // NOTE: !!ALWAYS USE `Real`!! NEVER `Int`
        // That's because z3 does the computation in that chosen format and
        // thus things like divisions get truncated, leading to incorrect
        // results, or be unsolvable/unsatisfiable.
        // The solutions should still be essentially whole numbers.
        let vars = names
            .into_iter()
            .map(|name| {
                (
                    name.clone(),
                    (
                        Real::new_const(format!("{}_x", &name)),
                        Real::new_const(format!("{}_y", &name)),
                    ),
                )
            })
            .collect::<FxHashMap<_, _>>();

        // Create the equations
        instructions.iter().for_each(|(name, list)| {
            let (name_x, name_y) = vars.get(name).unwrap();

            for i in list {
                match i {
                    Instruction::At { x, y } => {
                        solver.assert(Bool::and(&[
                            &name_x.eq(Real::from_rational(*x, 1)),
                            &name_y.eq(Real::from_rational(*y, 1)),
                        ]));
                    }
                    Instruction::From { other, dx, dy } => {
                        let (other_x, other_y) = vars.get(other).unwrap();
                        solver.assert(&Bool::and(&[
                            &name_x.eq(other_x + Real::from_rational(*dx, 1)),
                            &name_y.eq(other_y + Real::from_rational(*dy, 1)),
                        ]));
                    }
                    Instruction::Between { left, right } => {
                        let (left_x, left_y) = vars.get(left).unwrap();
                        let (right_x, right_y) = vars.get(right).unwrap();
                        solver.assert(&Bool::and(&[
                            &name_x.eq((left_x + right_x) / Real::from_rational(2, 1)),
                            &name_y.eq((left_y + right_y) / Real::from_rational(2, 1)),
                        ]));
                    }
                }
            }
        });

        // Find the solution
        if solver.check(&[]) != SatResult::Sat {
            return Err(anyhow!("unsatisfiable machine"));
        }

        let model = solver.get_model().unwrap();

        // let (x_x, x_y) = vars.get(&String::from("SHOVEL")).unwrap();
        // let result = (
        //     model.eval(x_x, true).unwrap(),
        //     model.eval(x_y, true).unwrap(),
        // );
        // eprintln!("part1 {result:?}");

        let (x_x, x_y) = vars.get("X").unwrap();
        let result = (
            model.eval(x_x, true).unwrap().approx_f64().round() as i64,
            model.eval(x_y, true).unwrap().approx_f64().round() as i64,
        );

        // let stats = solver.get_statistics();
        // println!("stats: {stats:?}");

        Ok(format!("{result:?}"))
    })
}

// #[cfg(test)]
// mod test {
//     use super::*;
//     use rstest::rstest;

//     #[test]
//     fn compare_base() {
//         // input sample matches
//         assert_eq!(
//             super::run(None, &INPUT_SAMPLE[1..]).unwrap(),
//             crate::part2::run(None, &INPUT_SAMPLE[1..]).unwrap()
//         );

//         // personal sample matches
//         let (filename, input) = common::read_input_u8!(None).unwrap();
//         assert_eq!(
//             super::run(filename.clone(), &input).unwrap(),
//             crate::part2::run(filename, &input).unwrap()
//         );
//     }
// }
