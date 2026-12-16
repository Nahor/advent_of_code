// Same as 1st attempt, but tried to resolved from the bottom-up

use std::mem::DropGuard;

use anyhow::{Result, anyhow};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{Instruction, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let instructions = parse(filename, content)?;
    process(instructions)
}

fn print(
    nodes: &FxHashMap<String, Vec<Instruction>>,
    solved: Option<&FxHashMap<String, (i64, i64)>>,
) -> Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::File::create("graph.dot").unwrap();
    writeln!(
        file,
        "digraph lava {{
        scale=1.5
        splines=true
        layout=neato
        X [style=filled,fillcolor=red]
        SHOVEL [style=filled,fillcolor=red]
        "
    )?;
    for (node, list) in nodes {
        for instr in list {
            match instr {
                Instruction::At { x, y } => writeln!(
                    file,
                    "{node} [shape=box,style=filled,color=\".7 .3 1.0\";label=\"{node}\n{x},{y}\"];"
                )?,
                Instruction::From { other, dx, dy } => writeln!(
                    file,
                    "{node} -> {other} [label=\"{dx},{dy}\",color=\"green\"];"
                )?,
                Instruction::Between { left, right } => {
                    writeln!(file, "{node} -> {left} [color=\"blue\"];")?;
                    writeln!(file, "{node} -> {right} [color=\"blue\"];")?;
                }
                Instruction::Extend { start, end } => {
                    writeln!(file, "{node} -> {start} [color=\"purple\"];")?;
                    writeln!(file, "{node} -> {end} [color=\"purple\"];")?;
                }
                Instruction::Alias { other } => todo!(),
            }
        }
    }
    if let Some(solved) = solved {
        for (node, (x, y)) in solved {
            writeln!(
                file,
                "{node} [shape=box,style=filled,color=\".7 .3 1.0\";label=\"{node}\n{x},{y}\"];"
            )?;
        }
    }

    writeln!(file, "}}")?;

    println!("PSSKB {:?}", nodes.get("PSSKB"));
    println!("BQDDK {:?}", nodes.get("BQDDK"));
    Ok(())
}

pub fn process(mut instructions: FxHashMap<String, Vec<Instruction>>) -> Result<String> {
    add_alternate_intructions(&mut instructions);
    resolve(&mut instructions)?;

    let result = process_node(&mut instructions, &mut FxHashSet::default(), "X".into())
        .ok_or(anyhow!("couldn't solve X"))?;
    Ok(format!("{result:?}").to_string())
}

fn resolve(instructions: &mut FxHashMap<String, Vec<Instruction>>) -> Result<()> {
    let mut solved = FxHashMap::<String, (i64, i64)>::default();

    loop {
        let new = instructions
            .iter()
            .filter_map(|(node, list)| {
                list.iter()
                    .find_map(|instruction| match instruction {
                        Instruction::At { x, y } => Some((*x, *y)),
                        Instruction::From { other, dx, dy } => {
                            solved.get(other).map(|(x, y)| (x + dx, y + dx))
                        }
                        Instruction::Between { left, right } => {
                            solved.get(left).and_then(|(x1, y1)| {
                                solved
                                    .get(right)
                                    .map(|(x2, y2)| ((x1 + x2) / 2, (y1 + y2) / 2))
                            })
                        }
                        Instruction::Extend { start, end } => {
                            solved.get(start).and_then(|(x1, y1)| {
                                solved
                                    .get(end)
                                    .map(|(x2, y2)| ((x1 + x1 - x2) / 2, (y1 + y1 - y2) / 2))
                            })
                        }
                        Instruction::Alias { other } => solved.get(other).copied(),
                    })
                    .map(|coord| (node.clone(), coord))
            })
            .collect::<Vec<_>>();

        if new.is_empty() {
            break;
        }
        new.into_iter().for_each(|(node, coord)| {
            instructions.remove(&node);
            solved.insert(node, coord);
        });
    }

    print(&instructions, Some(&solved))?;
    eprintln!("solved {}, unsolved {}", solved.len(), instructions.len());
    eprintln!(
        "solved {:?}",
        solved.into_iter().sorted_by(|(k1, _), (k2, _)| k1.cmp(k2))
    );
    eprintln!("unsolved {:?}", instructions.keys().sorted());

    Err(anyhow!("foo"))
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
