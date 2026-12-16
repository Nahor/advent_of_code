// Adding inverted instructions (e.g. if a->b, then add b<-a), then trying to
// resolve from X (top-to-bottom), like in part1.
//
// But that's not enough because if B1=Between(A1, B2) and B2=Between(B1, A2),
// if A1 and A2 are known, B1 is 1/3rd between A1,A2, and B2 is 2/3rd between.
// But instructions won't be able to resolved that.

use anyhow::Result;
use good_lp::{Solution, SolverModel, clarabel, constraint, variable, variables};
use rustc_hash::{FxHashMap, FxHashSet};
use smartstring::{Compact, SmartString};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(instructions: FxHashMap<SmartString<Compact>, Vec<Instruction>>) -> Result<String> {
    // Get all the names (not all names are keys)
    let mut names = FxHashSet::from_iter(instructions.keys());
    instructions.values().for_each(|list| {
        list.iter().for_each(|i| match i {
            Instruction::At { .. } => (),
            Instruction::From { other, .. } => {
                names.insert(other);
            }
            Instruction::Between { left, right } => {
                names.insert(left);
                names.insert(right);
            }
        });
    });

    let mut vars = variables! {};

    // Create the variables
    let var_map = names
        .into_iter()
        .map(|name| (name.clone(), (vars.add(variable()), vars.add(variable()))))
        .collect::<FxHashMap<_, _>>();

    // Create the constraints
    let mut solver = vars.maximise(0).using(clarabel);
    for (name, list) in instructions {
        let (name_x, name_y) = var_map.get(&name).unwrap();

        for i in list {
            match i {
                Instruction::At { x, y } => {
                    solver = solver
                        .with(constraint!(*name_x == x as f64))
                        .with(constraint!(*name_y == y as f64));
                }
                Instruction::From { other, dx, dy } => {
                    let (other_x, other_y) = var_map.get(&other).unwrap();
                    solver = solver
                        .with(constraint!(*name_x == (*other_x + dx as f64)))
                        .with(constraint!(*name_y == (*other_y + dy as f64)));
                }
                Instruction::Between { left, right } => {
                    let (left_x, left_y) = var_map.get(&left).unwrap();
                    let (right_x, right_y) = var_map.get(&right).unwrap();
                    solver = solver
                        .with(constraint!(*name_x == ((*left_x + *right_x) / 2.0)))
                        .with(constraint!(*name_y == ((*left_y + *right_y) / 2.0)));
                }
            }
        }
    }

    // Get the solution
    let solution = solver.solve()?;
    let (x_x, x_y) = var_map.get(&SmartString::from("X")).unwrap();
    let result = (solution.value(*x_x) as i64, solution.value(*x_y) as i64);

    Ok(format!("{result:?}"))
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
