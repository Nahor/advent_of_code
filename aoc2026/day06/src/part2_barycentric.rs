// From a post on reddit about barycentric coordinates
// Not faster than my implementation, but works on the test as well (i.e.
// with random rotation and scaling of the real coordinates)

use anyhow::Result;
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<String> {
    let nodes = parse(filename, content)?;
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

    let a = (grid_coord.get(&2).unwrap().unwrap().0 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().0 as f64);
    let b = (grid_coord.get(&3).unwrap().unwrap().0 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().0 as f64);
    let c = (grid_coord.get(&2).unwrap().unwrap().1 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().1 as f64);
    let d = (grid_coord.get(&3).unwrap().unwrap().1 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().1 as f64);
    let p = (grid_coord.get(&target).unwrap().unwrap().0 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().0 as f64);
    let q = (grid_coord.get(&target).unwrap().unwrap().1 as f64)
        - (grid_coord.get(&1).unwrap().unwrap().1 as f64);
    let u = (d * p - b * q) / (a * d - b * c);
    let v = (a * q - c * p) / (a * d - b * c);

    let result = (
        (real_coord[0].0 as f64
            + (real_coord[1].0 as f64 - real_coord[0].0 as f64) * u
            + (real_coord[2].0 as f64 - real_coord[0].0 as f64) * v)
            .round() as u64,
        (real_coord[0].1 as f64
            + (real_coord[1].1 as f64 - real_coord[0].1 as f64) * u
            + (real_coord[2].1 as f64 - real_coord[0].1 as f64) * v)
            .round() as u64,
    );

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
    if update_coord(corner, (0, 0)) {
        return;
    }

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
            if update_coord(border, (i + 1, 0)) {
                return;
            }
            visited.insert(inner);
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
    // eprintln!("{grid:?}");
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    //#[ignore = "test includes scaling and abritrary rotation"] // my input is just some translation and axis swapping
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
