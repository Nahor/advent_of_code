use anyhow::Result;
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let nodes = parse(filename, content)?;
    // print(&nodes);
    process(nodes)
}

pub fn process(nodes: FxHashMap<i64, FxHashSet<i64>>) -> Result<String> {
    let node = 2026;
    let coord = [(47, 30), (29, 59), (56, 35)];
    compute(nodes, node, coord)
}

fn compute(
    nodes: FxHashMap<i64, FxHashSet<i64>>,
    target: i64,
    real_coord: [(i64, i64); 3],
) -> Result<String> {
    let mut grid_coord = FxHashMap::default();
    grid_coord.insert(1, None);
    grid_coord.insert(2, None);
    grid_coord.insert(3, None);
    grid_coord.insert(target, None);

    let mut update_main_coord = |node, coord| {
        if let Some(node_coord) = grid_coord.get_mut(&node) {
            *node_coord = Some(coord);
            grid_coord.values().all(|v| v.is_some())
        } else {
            false
        }
    };

    compute_coordinates(nodes, &mut update_main_coord);

    // Find the right coord mapping
    // There are 8 possibilities (4 corners, 2 axis)
    // Assumes a 1:1 scale (i.e. only rotation, mirror, translation transforms)
    // Use node 1 as the origin. Will use node 2 & 3 to validate
    let ref_real_coord = real_coord[0];
    let ref_grid_coord = grid_coord
        .get(&1)
        .unwrap()
        .map(|(x, y)| (x as i64, y as i64))
        .expect("no coord for node 1");
    let grid_to_real: Vec<Box<dyn Fn((usize, usize)) -> (i64, i64)>> = vec![
        // (0,0) is bottom-left real coord
        Box::new(|(x, y)| {
            (
                (x as i64) - ref_grid_coord.0 + ref_real_coord.0,
                (y as i64) - ref_real_coord.1 + ref_grid_coord.1,
            )
        }),
        // (0,0) is bottom-left real coord, X/Y swapped
        Box::new(|(x, y)| {
            (
                (x as i64) - ref_grid_coord.0 + ref_real_coord.1,
                (y as i64) - ref_real_coord.1 + ref_grid_coord.0,
            )
        }),
        // (side,0) is bottom-left real coord
        Box::new(|(x, y)| {
            (
                ref_grid_coord.0 - (x as i64) + ref_real_coord.0,
                (y as i64) - ref_real_coord.1 + ref_grid_coord.1,
            )
        }),
        // (side,0) is bottom-left real coord, X/Y swapped
        Box::new(|(x, y)| {
            (
                ref_grid_coord.0 - (x as i64) + ref_real_coord.1,
                (y as i64) - ref_real_coord.1 + ref_grid_coord.0,
            )
        }),
        // (side,side) is bottom-left real coord
        Box::new(|(x, y)| {
            (
                ref_grid_coord.0 - (x as i64) + ref_real_coord.0,
                ref_real_coord.1 - (y as i64) + ref_grid_coord.1,
            )
        }),
        // (side,side) is bottom-left real coord, X/Y swapped
        Box::new(|(x, y)| {
            (
                ref_grid_coord.0 - (x as i64) + ref_real_coord.1,
                ref_real_coord.1 - (y as i64) + ref_grid_coord.0,
            )
        }),
        // (0,side) is bottom-left real coord
        Box::new(|(x, y)| {
            (
                (x as i64) - ref_grid_coord.0 + ref_real_coord.0,
                ref_real_coord.1 - (y as i64) + ref_grid_coord.1,
            )
        }),
        // (0,side) is bottom-left real coord, X/Y swapped
        Box::new(|(x, y)| {
            (
                (x as i64) - ref_grid_coord.0 + ref_real_coord.1,
                ref_real_coord.1 - (y as i64) + ref_grid_coord.0,
            )
        }),
    ];

    // Find which mapping correctly computes the coord for node 2&3
    // Then apply to the target node
    let result = grid_to_real
        .iter()
        .enumerate()
        .find(|(_i, map_fn)| {
            let p2 = (*map_fn)(grid_coord.get(&2).unwrap().unwrap());
            let p3 = (*map_fn)(grid_coord.get(&3).unwrap().unwrap());
            // eprintln!("mapping {_i} => {p2:?}, {p3:?}");
            p2 == real_coord[1] && p3 == real_coord[2]
        })
        .map(|(_, map_fn)| (*map_fn)(grid_coord.get(&target).unwrap().unwrap()))
        .expect("no mapping found");

    Ok(format!("{result:?}").to_string())
}

// `update_coord` let the caller store coordinates of interests. Returns true
// when caller is done (i.e. it has all the coordinates it wanted)
fn compute_coordinates<F>(nodes: FxHashMap<i64, FxHashSet<i64>>, update_coord: &mut F)
where
    F: FnMut(i64, (usize, usize)) -> bool,
{
    let corner = nodes
        .iter()
        .find(|(_, list)| list.len() == 2)
        .map(|(node, _)| *node)
        .expect("no corner found");
    // eprintln!("corner: {corner:?}");

    let side = nodes.len().isqrt();
    assert_eq!(side * side, nodes.len(), "expected a square grid");

    let mut visited = FxHashSet::default();
    let mut grid: Vec<Vec<i64>> = vec![vec![0; side]; side];
    grid[0][0] = corner;
    visited.insert(corner);
    // fill the first 2 rows
    for i in 0..side {
        let node = grid[0][i];

        // Find the neighbor with the least amount of neighbors (i.e. a corner, or a border)
        let node_neighbors = nodes
            .get(&node)
            .expect(&format!("node {node} ([0,{i}]) has no neighbors"))
            .iter()
            .copied()
            .filter(|n| !visited.contains(n))
            .map(|n| {
                (
                    n,
                    nodes
                        .get(&n)
                        .expect(&format!("unknown node {n}").to_string())
                        .len(),
                )
            })
            .sorted_by_key(|(_, len)| *len)
            .map(|(n, _)| n)
            .collect_vec();
        if let &[neighbor] = node_neighbors.as_slice() {
            assert_eq!(i + 1, side);
            grid[1][i] = neighbor;
            visited.insert(neighbor);
            if update_coord(neighbor, (i, 1)) {
                return;
            }
        } else if let &[border, inner] = node_neighbors.as_slice() {
            grid[0][i + 1] = border;
            grid[1][i] = inner;
            visited.insert(border);
            visited.insert(inner);
            if update_coord(border, (i + 1, 0)) {
                return;
            }
            if update_coord(inner, (i, 1)) {
                return;
            }
        } else {
            panic!(
                "too many neighbors ({}) for node {node}",
                node_neighbors.len()
            );
        }
    }

    // fill the remaining rows
    for j in 2..side {
        for i in 0..side {
            let node = grid[j - 1][i];
            let node_neighbors = nodes
                .get(&node)
                .expect(&format!("node {node} ([0,{i}]) has no neighbors"))
                .iter()
                .copied()
                .filter(|n| !visited.contains(n))
                .collect_vec();
            assert_eq!(
                node_neighbors.len(),
                1,
                "expected 1 unvisited neighbor, got {} for node {}",
                node_neighbors.len(),
                node
            );

            let neighbor = node_neighbors[0];
            grid[j][i] = neighbor;
            visited.insert(neighbor);
            if update_coord(neighbor, (i, j)) {
                return;
            }
        }
    }

    // eprintln!("row 0: {:?}", grid[0]);
    // eprintln!("row {}: {:?}", side - 1, grid[side - 1]);
    // eprintln!("main coord: {:?}", main_grid_coord);
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[ignore = "test includes scaling and abritrary rotation"] // my input is just some translation and axis swapping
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
