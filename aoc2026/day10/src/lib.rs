pub mod parse;
pub mod part1;
pub mod part2;
pub mod part2_astar;
pub mod part2_dijkstra;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Space,
    Wall,
    Robot,
    Shelter,
}

#[derive(Debug, Clone, Default)]
pub struct Region {
    width: usize,
    height: usize,
    data: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    U,
    D,
    L,
    R,
}
impl From<Direction> for char {
    fn from(value: Direction) -> Self {
        match value {
            Direction::U => 'U',
            Direction::D => 'D',
            Direction::L => 'L',
            Direction::R => 'R',
        }
    }
}

fn get_dir_all(prev_pos: &Vec<(isize, isize)>, next_pos: &Vec<(isize, isize)>) -> Direction {
    prev_pos.iter().zip(next_pos).find_map(get_dir).unwrap()
}

fn get_dir((src, dst): (&(isize, isize), &(isize, isize))) -> Option<Direction> {
    let (sx, sy) = src;
    let (dx, dy) = dst;
    if dy < sy {
        Some(Direction::U)
    } else if sy < dy {
        Some(Direction::D)
    } else if dx < sx {
        Some(Direction::L)
    } else if sx < dx {
        Some(Direction::R)
    } else {
        None
    }
}
