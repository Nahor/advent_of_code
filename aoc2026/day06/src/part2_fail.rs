use std::collections::VecDeque;

use anyhow::{Result, anyhow};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::parse::parse;

// DOES NOT WORK
// Compute the distances from node 1,2,3 to node 2026
// Find the one coordinate that is at that distance from all 3 nodes
// => Got 19 nodes. The perimeters of the diamond shapes overlap

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let nodes = parse(filename, content)?;
    // print(&nodes);
    process(nodes)
}

// fn print(nodes: &FxHashMap<i64, FxHashSet<i64>>) {
//     use std::io::Write as _;
//     let mut file = std::fs::File::create("graph.dot").unwrap();
//     writeln!(
//         file,
//         r#"graph Grid {{
//       layout=neato
//       rank=same
//       1 [style=filled,fillcolor=red]
//       2 [style=filled,fillcolor=green]
//       3 [style=filled,fillcolor=blue]
//       2026 [style=filled,fillcolor=magenta]"#
//     )
//     .unwrap();
//     for (id, conns) in nodes {
//         for conn in conns.iter() {
//             //if id < conn {
//             writeln!(file, "  {id} -- {conn}").unwrap();
//             //}
//         }
//     }
//     writeln!(file, r#"}}"#).unwrap();
// }

pub fn process(nodes: FxHashMap<i64, FxHashSet<i64>>) -> Result<String> {
    let node = 2026;
    let coord = [(47, 30), (29, 59), (56, 35)];
    compute(nodes, node, coord)
}

fn compute(
    nodes: FxHashMap<i64, FxHashSet<i64>>,
    node: i64,
    coord: [(i64, i64); 3],
) -> Result<String> {
    // compute distance for `node` to `1` `2` & `3`
    let distances = [1, 2, 3]
        .into_iter()
        .map(|source| compute_distance(&nodes, source, node))
        .collect::<Vec<_>>();
    // eprintln!("distances: {distances:?}");

    // trilateration using manhattan distance
    let candidates = trilaterate(&coord, &distances);
    // eprintln!("candidates: {candidates:?}");

    assert_eq!(
        candidates.len(),
        1,
        "expected 1 candidate, got {}",
        candidates.len()
    );

    candidates
        .first()
        .map(|coord| format!("{coord:?}").to_string())
        .ok_or(anyhow!("no candidate"))
}

fn compute_distance(nodes: &FxHashMap<i64, FxHashSet<i64>>, source: i64, target: i64) -> i64 {
    let mut visited = FxHashSet::default();
    visited.insert(source);
    let mut pending = VecDeque::from([(source, 0)]);
    while let Some((node, distance)) = pending.pop_front() {
        for neighbor in nodes
            .get(&node)
            .expect("unknown node {node}")
            .iter()
            .copied()
        {
            if neighbor == target {
                return distance + 1;
            }
            if visited.contains(&neighbor) {
                continue;
            }
            pending.push_back((neighbor, distance + 1));
            visited.insert(neighbor);
        }
    }
    panic!("node {target} not found");
}

fn trilaterate(coord: &[(i64, i64)], distances: &[i64]) -> Vec<(i64, i64)> {
    // generate perimeters of the first distance
    let perimeter = (-distances[0]..0)
        .zip(0..distances[0])
        .chain((0..=distances[0]).zip((0..=distances[0]).rev()))
        .chain(((0..distances[0]).rev()).zip((-distances[0]..0).rev()))
        .chain((((-distances[0] + 1)..0).rev()).zip((-distances[0] + 1)..0))
        .map(|(dx, dy)| (coord[0].0 + dx, coord[0].1 + dy));

    perimeter
        .filter(|(x, y)| {
            (x - coord[1].0).abs() + (y - coord[1].1).abs() == distances[1]
                && (x - coord[2].0).abs() + (y - coord[2].1) == distances[2]
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(&br#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#[1..],
        7,
        [(11,20),(10,22),(12,20)],
        "(12, 22)")] // slicing to remove leading \n, used for convenient formatting
    fn sample(
        #[case] input: &[u8],
        #[case] node: i64,
        #[case] coord: [(i64, i64); 3],
        #[case] expected: String,
    ) {
        let nodes = parse(None, input).unwrap();
        assert_eq!(compute(nodes, node, coord).unwrap(), expected);
    }

    // Commented out, since this only applies to alternative implementations
    // #[test]
    // fn compare_base() {
    //     // input sample matches
    //     assert_eq!(
    //         super::run(None, &INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part2::run(None, &INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     // personal sample matches
    //     let (filename, input) = common::read_input_u8!(None).unwrap();
    //     assert_eq!(
    //         super::run(filename.clone(), &input).unwrap(),
    //         crate::part2::run(filename, &input).unwrap()
    //     );
    // }
}
