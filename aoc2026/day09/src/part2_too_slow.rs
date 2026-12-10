// See about "wave function collapse"
// https://en.wikipedia.org/wiki/Wave_function_collapse_(algorithm)

/*
- `collapse` should be called `collapse`
- create queue with `(0,0, [F])`
- loop
  - pop possibility
    - if none
      - clear cell
      - pop queue
      - continue
    - set cell
    - collapse&validate
      - if fail
        - continue
    - follow trace
      - if start
        - check for remaining empty cell
        - if none => found solution (the? a?)
          - calculate cost
          - if "the" => return cost
          - if "a" => store min cost & continue
        - continue
    - get possibilities
    - push to queue
*/

use anyhow::Result;
use rustc_hash::FxHashSet;

use crate::{Cell, Traces, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let grid = parse(filename, content)?;
    process(grid)
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Left,
    Down,
    Right,
}
impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

pub fn process(mut grid: Vec<Vec<Cell>>) -> Result<usize> {
    solve(&mut grid)?;
    let result = estimate_cost(&grid);
    Ok(result)
}

pub fn solve(grid: &mut Vec<Vec<Cell>>) -> Result<usize> {
    let height = grid.len();
    let width = grid[0].len();

    collapse(grid);

    let mut visited = vec![(0, 0)];
    // (visited_len, dir, pos, possibilities)
    // visited_len: length of the visited cell at this time including the current one
    //     => truncate to visited_len before doing the next possibility
    // dir: direction we were using when coming into the current cell. Used to know
    //     which way to go next.
    // pos: (x,y), grid coordinate of the current cell
    // possibilities: list of possible values for the current cell
    let mut queue = vec![(visited.len(), Direction::Up, (0, 0), vec![Cell::BelowRight])];
    // let start = std::time::Instant::now();
    // let mut last_update = 0;
    loop {
        // if start.elapsed().as_secs() > (last_update + 2) {
        //     last_update = start.elapsed().as_secs();
        //     println!("\x1b[3J");
        //     println!("{}", print_grid(grid));
        // }
        let (visited_len, direction, (x, y), cell) = {
            let (visited_len, direction, (x, y), list) = &mut queue
                .last_mut()
                .expect("queue should always have something");
            let Some(cell) = list.pop() else {
                // we've done all the options for this list and couldn't find a solution
                // => time to backtrack
                grid[*y][*x] = Cell::Damaged;
                // eprintln!("reseting {x},{y}");
                queue.pop();
                continue;
            };
            (*visited_len, *direction, (*x, *y), cell)
        };
        visited.truncate(visited_len);

        grid[y][x] = cell;
        // eprintln!("{x},{y} from {direction}\n{}", print_grid(&grid));

        let (mut next_dir, mut next_x, mut next_y) = (direction, x, y);
        loop {
            match (next_dir, grid[next_y][next_x]) {
                (Direction::Right, Cell::AboveLeft)
                | (Direction::Up, Cell::Vertical)
                | (Direction::Left, Cell::AboveRight) => {
                    (next_dir, next_x, next_y) = (Direction::Up, next_x, next_y - 1)
                }
                (Direction::Up, Cell::BelowRight)
                | (Direction::Right, Cell::Horizontal)
                | (Direction::Down, Cell::AboveRight) => {
                    (next_dir, next_x, next_y) = (Direction::Right, next_x + 1, next_y)
                }
                (Direction::Left, Cell::BelowRight)
                | (Direction::Down, Cell::Vertical)
                | (Direction::Right, Cell::BelowLeft) => {
                    (next_dir, next_x, next_y) = (Direction::Down, next_x, next_y + 1)
                }
                (Direction::Up, Cell::BelowLeft)
                | (Direction::Left, Cell::Horizontal)
                | (Direction::Down, Cell::AboveLeft) => {
                    (next_dir, next_x, next_y) = (Direction::Left, next_x - 1, next_y)
                }

                _ => panic!(
                    "invalid cell {next_x},{next_y} from {next_dir}\n{}",
                    print_grid(&grid)
                ),
            };
            if grid[next_y][next_x] == Cell::Damaged {
                break;
            }
            if (next_x == 0) && (next_y == 0) {
                // Looped the loop
                // eprintln!("Found a loop");
                break;
            }
            visited.push((next_x, next_y));
        }

        // Verify that all the cell with a trace have been visited
        if (next_x == 0) && (next_y == 0) {
            // eprintln!("Checking the loop");
            let visited_hash = FxHashSet::from_iter(visited.iter());
            if (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .all(|(x, y)| {
                    let b = visited_hash.contains(&(x, y))
                        || matches!(grid[y][x], Cell::Blocked | Cell::Damaged);
                    if !b {
                        // eprintln!(
                        //     "fail loop check at {x},{y}, visited: {}, grid: {}",
                        //     visited_hash.contains(&(x, y)),
                        //     grid[y][x]
                        // );
                    }
                    b
                })
            {
                // Found the (?) solution
                break;
            }

            // Some cell not visited, try the next possibility
            continue;
        }

        // Found the next damaged trace, prepare to iterate over it
        visited.push((next_x, next_y));
        let next_visited_len = visited.len();
        let traces = get_traces(&grid, next_x, next_y);
        let next_possibilities = grid[next_y][next_x]
            .get_possibilities(traces)
            .expect("expected damaged cell");
        if next_possibilities.is_empty() {
            // no further option for this cell, backtrack
            continue;
        }
        // eprintln!(
        //     "=> {next_x},{next_y} from {next_dir} (tr: {traces:?}) => {next_possibilities:?}"
        // );
        queue.push((
            next_visited_len,
            next_dir,
            (next_x, next_y),
            next_possibilities,
        ));
    }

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

fn get_traces(grid: &[Vec<Cell>], x: usize, y: usize) -> Traces {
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
    Traces {
        above: above_cell.traces().below,
        right: right_cell.traces().left,
        below: below_cell.traces().above,
        left: left_cell.traces().right,
    }
}

fn update_cell(grid: &mut [Vec<Cell>], x: usize, y: usize) -> bool {
    let traces = get_traces(grid, x, y);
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
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#[1..], 662985)]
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
"#[1..], 2663193)]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    #[rstest]
    #[case(&br#"
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#[1..],
        &br#"
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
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
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
"#[1..])]
    fn solve_sample(#[case] input: &[u8], #[case] expected: &[u8]) {
        let mut grid = parse(None, input).unwrap();
        let expected = parse(None, expected).unwrap();

        // eprintln!("solution for reference:\n{}", print_grid(&expected));

        _ = solve(&mut grid);

        assert_eq!(print_grid(&grid), print_grid(&expected));
    }

    #[rstest]
    #[case(&br#"
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
"#[1..], 662985)]
    #[case(&br#"
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
"#[1..], 2663193)]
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
