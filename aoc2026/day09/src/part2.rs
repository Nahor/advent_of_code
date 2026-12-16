// Relies on a particularity of the input:
// Some ambiguous cells can be disambiguated because if one touches a known cell
// and we follow the segment from there and we end up in an adjacent cell,
// then we know our cell cannot go to the adjacent one, since that would necessarily
// create a loop
//       AB─╮
//    ╭──╯⬤⬤│  if A and B each are damaged and ambiguous, A cannot connect to B
//    ╰─╌╌╌─╯  (in this case, it means B must be a `╰`/Above/Right)
//  This would generally not be sufficient to solve a random grid, but in this
//  case, this is enough to guarantee a unique solution
use std::fmt::Write;

use anyhow::Result;

use crate::{Cell, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let grid = parse(filename, content)?;
    process(grid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewCell(u8);
pub const UP: u8 = 1;
pub const DOWN: u8 = 2;
pub const LEFT: u8 = 4;
pub const RIGHT: u8 = 8;
pub const DIR_MASK: u8 = UP | DOWN | LEFT | RIGHT;
pub const FIXED: u8 = 0x80;

impl NewCell {
    pub fn clear_bits(&mut self, bits: u8) {
        self.0 &= !bits;
    }
    pub fn set(&mut self, bits: u8) {
        self.0 |= bits;
    }

    pub fn is_set(&self, bits: u8) -> bool {
        (self.0 & bits) == bits
    }
    pub fn dir_count(&self) -> u32 {
        (self.0 & DIR_MASK).count_ones()
    }

    pub fn cost(&self) -> usize {
        match self.0 {
            c if c == FIXED => 0,
            c if (c & FIXED) == 0 => 0,
            c if c == (FIXED | UP | DOWN) => 2,
            c if c == (FIXED | LEFT | RIGHT) => 3,
            c if c == (FIXED | DOWN | RIGHT) => 5,
            c if c == (FIXED | DOWN | LEFT) => 7,
            c if c == (FIXED | UP | RIGHT) => 11,
            c if c == (FIXED | UP | LEFT) => 13,
            _ => panic!("invalid cell {self}"),
        }
    }
}
impl std::fmt::Display for NewCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if (self.0 & FIXED) != 0 {
            f.write_char('@')?;
        }
        if (self.0 & LEFT) != 0 {
            f.write_char('L')?;
        }
        if (self.0 & RIGHT) != 0 {
            f.write_char('R')?;
        }
        if (self.0 & UP) != 0 {
            f.write_char('U')?;
        }
        if (self.0 & DOWN) != 0 {
            f.write_char('D')?;
        }
        Ok(())
    }
}

pub fn process(grid: Vec<Vec<Cell>>) -> Result<usize> {
    let mut grid = convert(grid);

    collapse(&mut grid);
    let result = estimate_cost(&grid);
    Ok(result)
}

fn convert(grid: Vec<Vec<Cell>>) -> Vec<Vec<NewCell>> {
    let height = grid.len();
    let width = grid[0].len();

    let mut new_vec = vec![vec![NewCell(UP | RIGHT | DOWN | LEFT); width]; height];
    for y in 0..height {
        for x in 0..width {
            match grid[y][x] {
                Cell::Blocked => {
                    new_vec[y][x] = NewCell(FIXED);
                    if x > 0 {
                        new_vec[y][x - 1].clear_bits(RIGHT);
                    }
                    if y > 0 {
                        new_vec[y - 1][x].clear_bits(DOWN);
                    }
                    if x < width - 1 {
                        new_vec[y][x + 1].clear_bits(LEFT);
                    }
                    if y < height - 1 {
                        new_vec[y + 1][x].clear_bits(UP);
                    }
                }
                Cell::Damaged => {}
                Cell::Vertical => {
                    new_vec[y][x] = NewCell(FIXED | UP | DOWN);
                    if x > 0 {
                        new_vec[y][x - 1].clear_bits(RIGHT);
                    }
                    if x < width - 1 {
                        new_vec[y][x + 1].clear_bits(LEFT);
                    }
                }
                Cell::Horizontal => {
                    new_vec[y][x] = NewCell(FIXED | LEFT | RIGHT);
                    if y > 0 {
                        new_vec[y - 1][x].clear_bits(DOWN);
                    }
                    if y < height - 1 {
                        new_vec[y + 1][x].clear_bits(UP);
                    }
                }
                Cell::BelowRight => {
                    new_vec[y][x] = NewCell(FIXED | DOWN | RIGHT);
                    if x > 0 {
                        new_vec[y][x - 1].clear_bits(RIGHT);
                    }
                    if y > 0 {
                        new_vec[y - 1][x].clear_bits(DOWN);
                    }
                }
                Cell::BelowLeft => {
                    new_vec[y][x] = NewCell(FIXED | DOWN | LEFT);
                    if x < width - 1 {
                        new_vec[y][x + 1].clear_bits(LEFT);
                    }
                    if y > 0 {
                        new_vec[y - 1][x].clear_bits(DOWN);
                    }
                }
                Cell::AboveRight => {
                    new_vec[y][x] = NewCell(FIXED | UP | RIGHT);
                    if x > 0 {
                        new_vec[y][x - 1].clear_bits(RIGHT);
                    }
                    if y < height - 1 {
                        new_vec[y + 1][x].clear_bits(UP);
                    }
                }
                Cell::AboveLeft => {
                    new_vec[y][x] = NewCell(FIXED | UP | LEFT);
                    if x < width - 1 {
                        new_vec[y][x + 1].clear_bits(LEFT);
                    }
                    if y < height - 1 {
                        new_vec[y + 1][x].clear_bits(UP);
                    }
                }
            }
        }
    }

    // eprintln!("converted:\n{}", print_grid(&new_vec));
    new_vec
}

fn collapse(grid: &mut [Vec<NewCell>]) {
    let height = grid.len();
    let width = grid[0].len();

    loop {
        let changed = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .filter(|(x, y)| collapse_cell(grid, *x, *y))
            .count();
        if changed == 0 {
            // eprintln!("no change");
            break;
        }
        // eprintln!("iterate:\n{}", print_grid(grid));
    }
}

fn collapse_cell(grid: &mut [Vec<NewCell>], x: usize, y: usize) -> bool {
    let height = grid.len();
    let width = grid[0].len();

    let mut cell_val = grid[y][x];
    if cell_val.is_set(FIXED) {
        return false;
    }

    // eprintln!("collapsing @{x},{y}: {}", cell_val,);

    let can_left = x > 0 && grid[y][x - 1].is_set(RIGHT);
    let must_left = x > 0 && grid[y][x - 1].is_set(FIXED | RIGHT);
    let can_up = y > 0 && grid[y - 1][x].is_set(DOWN);
    let must_up = y > 0 && grid[y - 1][x].is_set(FIXED | DOWN);
    let can_right = x < (width - 1) && grid[y][x + 1].is_set(LEFT);
    let must_right = x < (width - 1) && grid[y][x + 1].is_set(FIXED | LEFT);
    let can_down = y < (height - 1) && grid[y + 1][x].is_set(UP);
    let must_down = y < (height - 1) && grid[y + 1][x].is_set(FIXED | UP);

    let old = cell_val;
    // We can got <dir> clear it's bit
    if !can_left {
        cell_val.clear_bits(LEFT);
    }
    if !can_up {
        cell_val.clear_bits(UP);
    }
    if !can_right {
        cell_val.clear_bits(RIGHT);
    }
    if !can_down {
        cell_val.clear_bits(DOWN);
    }
    // If we have 2 <dir> required, clear the other ones
    if (must_left as i32 + must_right as i32 + must_up as i32 + must_down as i32) == 2 {
        if can_left && !must_left {
            cell_val.clear_bits(LEFT);
        }
        if can_up && !must_up {
            cell_val.clear_bits(UP);
        }
        if can_right && !must_right {
            cell_val.clear_bits(RIGHT);
        }
        if can_down && !must_down {
            cell_val.clear_bits(DOWN);
        }
    }

    let clear_from_end = |mut cell_val: NewCell, end_x, end_y| {
        if (end_x + 1) == x && end_y == y {
            cell_val.clear_bits(LEFT);
        }
        if end_x == x && (end_y + 1) == y {
            cell_val.clear_bits(UP);
        }
        if end_x == (x + 1) && end_y == y {
            cell_val.clear_bits(RIGHT);
        }
        if end_x == x && end_y == (y + 1) {
            cell_val.clear_bits(DOWN);
        }
        cell_val
    };

    if cell_val.dir_count() >= 3 {
        // eprintln!(
        //     "  check trace: (L{can_left},{must_left}) U({can_up},{must_up}) R({can_right},{must_right}) D({can_down},{must_down})"
        // );
        if must_left {
            if let Some((end_x, end_y)) = get_trace_end(grid, x - 1, y, LEFT) {
                cell_val = clear_from_end(cell_val, end_x, end_y);
            }
        }
        if must_up {
            if let Some((end_x, end_y)) = get_trace_end(grid, x, y - 1, UP) {
                cell_val = clear_from_end(cell_val, end_x, end_y);
            }
        }
        if must_right {
            if let Some((end_x, end_y)) = get_trace_end(grid, x + 1, y, RIGHT) {
                cell_val = clear_from_end(cell_val, end_x, end_y);
            }
        }
        if must_down {
            if let Some((end_x, end_y)) = get_trace_end(grid, x, y + 1, DOWN) {
                cell_val = clear_from_end(cell_val, end_x, end_y);
            }
        }
    }
    // eprintln!("   after collapse {} ({})", cell_val, cell_val.dir_count());

    if cell_val.dir_count() == 2 {
        cell_val.set(FIXED);
    } else if cell_val.dir_count() == 1 {
        panic!("bad cell @{x},{y}: {}\n{}", cell_val, print_grid(grid));
    }
    if old == cell_val {
        // eprintln!("no change @{x},{y}: {}", old);
        return false;
    }
    grid[y][x] = cell_val;
    // eprintln!(
    //     "   change @{x},{y}: {} -> {} ({})",
    //     old, grid[y][x], cell_val
    // );
    true
}

fn get_trace_end(grid: &[Vec<NewCell>], x: usize, y: usize, dir: u8) -> Option<(usize, usize)> {
    let mut x = x;
    let mut y = y;
    let mut dir = dir;

    // The first cell is expected to be set
    if !grid[y][x].is_set(FIXED) {
        return None;
    }
    loop {
        let cell = grid[y][x];
        // eprintln!("    tracing @{x},{y} from {dir} [{cell}]");
        let invert_dir = match dir {
            LEFT => RIGHT,
            RIGHT => LEFT,
            UP => DOWN,
            DOWN => UP,
            _ => unreachable!("not a direction ({dir}"),
        };
        match cell.0 {
            c if (c & FIXED) == 0 => {
                // Found the end of the trace segment
                // eprintln!("    found end @{x},{y}");
                return Some((x, y));
            }
            c if (c & !invert_dir) == FIXED | LEFT => {
                x -= 1;
                dir = LEFT;
            }
            c if (c & !invert_dir) == FIXED | RIGHT => {
                x += 1;
                dir = RIGHT;
            }
            c if (c & !invert_dir) == FIXED | UP => {
                y -= 1;
                dir = UP;
            }
            c if (c & !invert_dir) == FIXED | DOWN => {
                y += 1;
                dir = DOWN;
            }
            c => unreachable!(
                "unexpected cell value @{x},{y} from {dir}: {}  (checked: {:0b} - {})",
                cell,
                c & !invert_dir,
                (c & !invert_dir) == FIXED | UP
            ),
        }
    }
}

fn estimate_cost(grid: &[Vec<NewCell>]) -> usize {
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
fn print_grid(grid: &[Vec<NewCell>]) -> String {
    let height = grid.len();
    let width = grid[0].len();

    let mut buffer = String::with_capacity(height * (width + 1));
    for y in 0..height {
        for x in 0..width {
            let cell = grid.get(y).unwrap().get(x).unwrap();
            let c = match cell.0 {
                c if c == FIXED => '⬤',
                c if (c & FIXED) == 0 => '·',
                c if c == (FIXED | UP | DOWN) => '│',
                c if c == (FIXED | LEFT | RIGHT) => '─',
                c if c == (FIXED | DOWN | RIGHT) => '╭',
                c if c == (FIXED | DOWN | LEFT) => '╮',
                c if c == (FIXED | UP | RIGHT) => '╰',
                c if c == (FIXED | UP | LEFT) => '╯',
                c => '@', //panic!("invalid cell @{x},{y}: {cell}"),
            };

            buffer.push(c);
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
        let grid = parse(None, input).unwrap();
        let expected = parse(None, expected).unwrap();

        // eprintln!("solution for reference:\n{}", print_grid(&expected));
        let mut grid = convert(grid);
        let expected = convert(expected);

        collapse(&mut grid);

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
        assert_eq!(run(None, input).unwrap(), expected);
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
