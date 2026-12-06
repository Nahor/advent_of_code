use anyhow::Result;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<i64> {
    let nodes = parse(filename, content)?;
    process(nodes)
}

pub fn process(nodes: FxHashMap<i64, FxHashSet<i64>>) -> Result<i64> {
    let side = nodes.len().isqrt();
    assert_eq!(side * side, nodes.len(), "expected a square grid");
    assert_eq!(side % 2, 1, "expected square with a center");

    let corners = nodes
        .iter()
        .filter(|(_, list)| list.len() == 2)
        .map(|(node, _)| *node)
        .collect::<Vec<_>>();
    assert_eq!(corners.len(), 4, "expected 4 corners");
    // eprintln!("corners: {corners:?}");

    let mut candidate_lists = corners
        .iter()
        .map(|node| compute_center_candidates(&nodes, *node, side))
        .collect::<Vec<_>>();

    let mut center = candidate_lists.pop().unwrap();
    while let Some(other) = candidate_lists.pop() {
        center = center.intersection(&other).copied().collect();
    }
    // eprintln!("center: {center:?}");
    let result = center.into_iter().next().expect("expected 1 center");
    Ok(result)
}

fn compute_center_candidates(
    nodes: &FxHashMap<i64, FxHashSet<i64>>,
    corner: i64,
    size: usize,
) -> FxHashSet<i64> {
    let mut pending = FxHashSet::default();
    pending.insert(corner);
    let mut visited = pending.clone();
    for _ in 1..size {
        pending = pending
            .into_iter()
            .flat_map(|node| {
                nodes
                    .get(&node)
                    .expect("unknown node")
                    .iter()
                    .copied()
                    .filter(|other| !visited.contains(&other))
            })
            .collect();
        visited.extend(pending.iter());
    }
    pending
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], 6)] // slicing to remove leading \n, used for convenient formatting
    fn sample(#[case] input: &[u8], #[case] expected: i64) {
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
