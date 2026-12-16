use anyhow::Result;

use crate::{Cell, Traces, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let grid = parse(filename, content)?;
    process(grid)
}

pub fn process(mut grid: Vec<Vec<Cell>>) -> Result<usize> {
    collapse(&mut grid);
    let result = estimate_cost(&grid);
    Ok(result)
}

fn collapse(grid: &mut [Vec<Cell>]) {
    let height = grid.len();
    let width = grid[0].len();

    loop {
        let changed = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .filter(|(x, y)| update_cell(grid, *x, *y))
            .count();
        if changed == 0 {
            break;
        }
    }
}

fn update_cell(grid: &mut [Vec<Cell>], x: usize, y: usize) -> bool {
    let above_cell = grid
        .get(y.wrapping_sub(1))
        .and_then(|row| row.get(x))
        .copied()
        .unwrap_or(Cell::Blocked);
    let right_cell = grid
        .get(y)
        .and_then(|row| row.get(x + 1))
        .copied()
        .unwrap_or(Cell::Blocked);
    let below_cell = grid
        .get(y + 1)
        .and_then(|row| row.get(x))
        .copied()
        .unwrap_or(Cell::Blocked);
    let left_cell = grid
        .get(y)
        .and_then(|row| row.get(x.wrapping_sub(1)))
        .copied()
        .unwrap_or(Cell::Blocked);
    let traces = Traces {
        above: above_cell.traces().below,
        right: right_cell.traces().left,
        below: below_cell.traces().above,
        left: left_cell.traces().right,
    };

    let changed = grid
        .get_mut(y)
        .unwrap()
        .get_mut(x)
        .unwrap()
        .update_from_traces(traces);
    changed
}

fn estimate_cost(grid: &[Vec<Cell>]) -> usize {
    let height = grid.len();
    let width = grid[0].len();
    let mut cost = 0;
    for y in 0..height {
        for x in 0..width {
            let cell = grid.get(y).unwrap().get(x).unwrap();
            cost += cell.cost() * (1 + y + x * 1000);
        }
    }
    cost
}

#[allow(unused)]
fn print_grid(grid: &[Vec<Cell>]) -> String {
    let height = grid.len();
    let width = grid[0].len();

    let mut buffer = String::with_capacity(height * (width + 1));
    for y in 0..height {
        for x in 0..width {
            let cell = grid.get(y).unwrap().get(x).unwrap();
            buffer.push(cell.to_char());
        }
        buffer.push('\n');
    }
    buffer
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(&br#"
...#..
......
F...F.
L..7..
......
...#..
"#[1..], 290521)]
    #[case(&br#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#[1..], 1853455)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    #[rstest]
    #[case(&br#"
...#..
......
F...F.
L..7..
......
...#..
"#[1..],
        &br#"
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#[1..])]
    #[case(&br#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#[1..],
        &br#"
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"#[1..])]
    fn solve_sample(#[case] input: &[u8], #[case] expected: &[u8]) {
        let mut grid = parse(None, input).unwrap();
        let expected = parse(None, expected).unwrap();

        collapse(&mut grid);

        assert_eq!(print_grid(&grid), print_grid(&expected));
    }

    #[rstest]
    #[case(&br#"
F-7
|#|
L-J
"#[1..], 50104)]
    fn cost_sample(#[case] input: &[u8], #[case] expected: usize) {
        let grid = parse(None, input).unwrap();
        let cost = estimate_cost(&grid);
        assert_eq!(cost, expected);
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
