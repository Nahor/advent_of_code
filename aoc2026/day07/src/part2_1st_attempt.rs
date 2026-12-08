// Adding inverted instructions (e.g. if a->b, then add b<-a), then trying to
// resolve from X (top-to-bottom), like in part1.
//
// But that's not enough because if B1=Between(A1, B2) and B2=Between(B1, A2),
// if A1 and A2 are known, B1 is 1/3rd between A1,A2, and B2 is 2/3rd between.
// But instructions won't be able to resolved that.

// With:
//    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
//    pub enum Instruction {
//        // ensure `At` is first, so that in a sorted array this is the first answer
//        // we get. This avoids iterating over the others if they are not yet solvable.
//        At { x: i64, y: i64 },
//        From { other: String, dx: i64, dy: i64 },
//        Between { left: String, right: String },

//        // The reverse of `Between`
//        Extend { start: String, end: String },
//        // When two names refer to the same coordinates
//        Alias { other: String },
//    }

use std::mem::DropGuard;

use anyhow::{Result, anyhow};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

pub fn process(mut instructions: FxHashMap<String, Vec<Instruction>>) -> Result<String> {
    add_alternate_intructions(&mut instructions);

    let result = process_node(&mut instructions, &mut FxHashSet::default(), "X".into())
        .ok_or(anyhow!("couldn't solve X"))?;
    Ok(format!("{result:?}").to_string())
}

fn add_alternate_intructions(instructions: &mut FxHashMap<String, Vec<Instruction>>) {
    // Add reverse instructions
    let names = instructions.keys().cloned().collect::<Vec<_>>();
    for name in names {
        let list = instructions.get(&name).cloned().unwrap();
        for i in list {
            match i {
                Instruction::At { .. } => (),
                Instruction::From { other, dx, dy } => add_instruction(
                    instructions,
                    other,
                    Instruction::From {
                        other: name.clone(),
                        dx: -dx,
                        dy: -dy,
                    },
                ),
                Instruction::Between { left, right } => {
                    add_instruction(
                        instructions,
                        right.clone(),
                        Instruction::Extend {
                            start: left.clone(),
                            end: name.clone(),
                        },
                    );
                    add_instruction(
                        instructions,
                        left.clone(),
                        Instruction::Extend {
                            start: right.clone(),
                            end: name.clone(),
                        },
                    );
                }
                Instruction::Extend { .. } | Instruction::Alias { .. } => (),
            }
        }
    }

    // // Find aliases (two names referring to the same coordinates)
    // let aliases = instructions
    //     .iter()
    //     .flat_map(|(k, list)| repeat(k).zip(list))
    //     .cartesian_product(
    //         instructions
    //             .iter()
    //             .flat_map(|(k, list)| repeat(k).zip(list)),
    //     )
    //     .filter_map(|((name1, i1), (name2, i2))| match (i1, i2) {
    //         (Instruction::At { x: x1, y: y1 }, Instruction::At { x: x2, y: y2 })
    //             if x1 == x2 && y1 == y2 && name1 != name2 =>
    //         {
    //             println!("alias {name1},{name2}");
    //             Some((name1.clone(), name2.clone()))
    //         }

    //         (
    //             Instruction::From {
    //                 other: other1,
    //                 dx: x1,
    //                 dy: y1,
    //             },
    //             Instruction::From {
    //                 other: other2,
    //                 dx: x2,
    //                 dy: y2,
    //             },
    //         ) if x1 == x2 && y1 == y2 => {
    //             if name1 == name2 && other1 != other2 {
    //                 Some((other1.clone(), other2.clone()))
    //             } else if name1 != name2 && other1 == other2 {
    //                 Some((name1.clone(), name2.clone()))
    //             } else {
    //                 None
    //             }
    //         }
    //         (
    //             Instruction::From {
    //                 other: other1,
    //                 dx: x1,
    //                 dy: y1,
    //             },
    //             Instruction::From {
    //                 other: other2,
    //                 dx: x2,
    //                 dy: y2,
    //             },
    //         ) if *x1 == -x2 && *y1 == -y2 => {
    //             if name1 == other2 && other1 != name2 {
    //                 Some((other1.clone(), name2.clone()))
    //             } else if name1 != other2 && other1 == name2 {
    //                 Some((name1.clone(), other2.clone()))
    //             } else {
    //                 None
    //             }
    //         }
    //         (
    //             Instruction::Between {
    //                 left: left1,
    //                 right: right1,
    //             },
    //             Instruction::Between {
    //                 left: left2,
    //                 right: right2,
    //             },
    //         ) => {
    //             if name1 == name2 && left1 == left2 && right1 != right2 {
    //                 Some((right1.clone(), right2.clone()))
    //             } else if name1 == name2 && left1 != left2 && right1 == right2 {
    //                 Some((left1.clone(), left1.clone()))
    //             } else if name1 != name2 && left1 == left2 && right1 == right2 {
    //                 Some((name1.clone(), name2.clone()))
    //             } else {
    //                 None
    //             }
    //         }
    //         _ => None,
    //     })
    //     .collect::<Vec<_>>();
    // for alias in aliases.into_iter() {
    //     instructions
    //         .entry(alias.0.clone())
    //         .or_default()
    //         .push(Instruction::Alias {
    //             other: alias.1.clone(),
    //         });
    //     instructions
    //         .entry(alias.1)
    //         .or_default()
    //         .push(Instruction::Alias { other: alias.0 });
    // }

    // Remove duplicates
    instructions.values_mut().for_each(|v| {
        v.sort();
        v.dedup();
    });
}

static START: std::sync::LazyLock<std::time::Instant> =
    std::sync::LazyLock::new(|| std::time::Instant::now());
static mut LAST: std::time::Duration = std::time::Duration::ZERO;
static mut COUNT: usize = 0;

pub fn process_node(
    instructions: &mut FxHashMap<String, Vec<Instruction>>,
    pending: &mut FxHashSet<String>,
    node: String,
) -> Option<(i64, i64)> {
    let node_instructions = instructions.get(&node).cloned().unwrap_or_default();

    unsafe {
        COUNT += 1;
        #[allow(static_mut_refs)]
        if START.elapsed().as_secs() - LAST.as_secs() > 2 {
            LAST = START.elapsed();
            eprintln!(
                "pending {}/{}, {}",
                pending.len(),
                instructions.len(),
                COUNT
            );
        }
    }

    if pending.contains(&node) {
        eprintln!("{:indent$}*** {node} loops", "", indent = pending.len() * 2);

        return None;
    }
    pending.insert(node.clone());
    let mut pending = DropGuard::new(pending, |pending| {
        pending.remove(&node);
    });

    let (x, y, replace) = node_instructions.iter().find_map(|i| match i {
        Instruction::At { x, y } => {
            // eprintln!(
            //     "{:indent$}{node} at {x},{y}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            Some((*x, *y, false))
        }
        Instruction::From { other, dx, dy } => {
            // eprintln!(
            //     "{:indent$}{node} from {other}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );

            let (x, y) = process_node(instructions, &mut *pending, other.clone())?;
            let (x, y) = (x + dx, y + dy);
            // eprintln!(
            //     "{:indent$}{node} <= {x},{y}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            Some((x, y, true))
        }
        Instruction::Between { left, right } => {
            // eprintln!(
            //     "{:indent$}{node} between {left},{right}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );

            _ = process_node(instructions, &mut *pending, left.clone());
            let (rx, ry) = process_node(instructions, &mut *pending, right.clone())?;
            let (lx, ly) = process_node(instructions, &mut *pending, left.clone())?;
            let (x, y) = ((lx + rx) / 2, (ly + ry) / 2);
            // eprintln!(
            //     "{:indent$}{node} <= {x},{y}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            Some((x, y, true))
        }
        Instruction::Extend { start, end } => {
            // eprintln!(
            //     "{:indent$}{node} extend {start},{end}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            _ = process_node(instructions, &mut *pending, start.clone());
            let (rx, ry) = process_node(instructions, &mut *pending, end.clone())?;
            let (lx, ly) = process_node(instructions, &mut *pending, start.clone())?;
            let (x, y) = (lx + lx - rx, ly + ly - ry);
            // eprintln!(
            //     "{:indent$}{node} <= {x},{y}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            Some((x, y, true))
        }
        Instruction::Alias { other } => {
            // eprintln!(
            //     "{:indent$}{node} alias {other}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            let (x, y) = process_node(instructions, &mut *pending, other.clone())?;
            // eprintln!(
            //     "{:indent$}{node} <= {x},{y}",
            //     "",
            //     indent = pending.len() * 2 - 2
            // );
            Some((x, y, true))
        }
    })?;
    if replace {
        let node_instructions = instructions.get_mut(&node).unwrap();
        node_instructions.clear();
        node_instructions.push(Instruction::At { x, y });
    }
    Some((x, y))
}

fn add_instruction(
    instructions: &mut FxHashMap<String, Vec<Instruction>>,
    name: String,
    i: Instruction,
) {
    instructions.entry(name).or_default().push(i);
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
