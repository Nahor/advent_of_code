use anyhow::{Result, anyhow};
use glam::{I64Vec2, i64vec2};
use itertools::Itertools;
use pathfinding::directed::dijkstra::dijkstra_all;
use rustc_hash::FxHashMap;

use crate::{Cell, Room, parse::parse};

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let rooms = parse(filename, content)?;
    process(rooms, 8)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}
impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Up => Direction::Down,
        }
    }
}
impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::ops::Add<Direction> for I64Vec2 {
    type Output = Self;

    fn add(self, rhs: Direction) -> Self::Output {
        match rhs {
            Direction::Right => self + I64Vec2::X,
            Direction::Down => self + I64Vec2::Y,
            Direction::Left => self + I64Vec2::NEG_X,
            Direction::Up => self + I64Vec2::NEG_Y,
        }
    }
}

// Work with the assumption that only the middle of a room border leads to valid paths,
// regardless of the recursion depth. Any other entrances lead to dead-ends eventually.
// Think of it are a sort of a Vicsek fractal or a Minkowski sausage.
//
// This means we only need to track the direction (i.e. border) with which we enter/exit
// a room. The only place we need a position is while processing a room's grid, to know
// which sub-room need to use next.

// K:
//   - char: name of the room,
//   - i8: recursion depth
//     - -1: mundane room
//     - 0: deployed room
//     - >0: recursion level
//   - Side: entry point
// V:
//   - Side: exit point
//   - cost
type Cache = FxHashMap<(char, i8, Direction), Vec<(Direction, usize)>>;

// static CACHE_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
// static CACHE_MISSES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn process(mut rooms: FxHashMap<char, Box<Room>>, depth: i8) -> Result<usize> {
    // Set the size (assumes all the rooms have the same size)
    let size = rooms
        .values()
        .next()
        .map(|room| room.mundane.len() as i64)
        .ok_or(anyhow!("No room"))?;
    rooms.values_mut().for_each(|room| room.size = size);

    let mut cache = Cache::default();
    // CACHE_HITS.store(0, std::sync::atomic::Ordering::Relaxed);
    // CACHE_MISSES.store(0, std::sync::atomic::Ordering::Relaxed);

    // Assume the starting point is the middle, otherwise, we have way too many starting points possible (`size^(depth+1)`)
    let result = get_recursive_neighbors(&mut cache, &mut rooms, 'T', Direction::Right, depth)
        .iter()
        .filter(|(pos, _)| *pos == Direction::Right)
        .map(|(_, cost)| cost)
        .min()
        .map(|cost| cost - 1) // because the end pos is one step outside the grid
        .unwrap();

    // let hits = CACHE_HITS.load(std::sync::atomic::Ordering::Relaxed);
    // let miss = CACHE_MISSES.load(std::sync::atomic::Ordering::Relaxed);
    // eprintln!(
    //     "hits: {hits} ({:.2}%), miss: {miss} ({:.2}%), total: {}",
    //     hits as f64 * 100.0 / (hits + miss) as f64,
    //     miss as f64 * 100.0 / (hits + miss) as f64,
    //     hits + miss,
    // );

    Ok(result)
}

fn get_mundane_neighbors(
    cache: &mut Cache,
    rooms: &mut FxHashMap<char, Box<Room>>,
    name: char,
    direction: Direction,
) -> Vec<(Direction, usize)> {
    let room = rooms.get(&name).unwrap().clone();

    if let Some(neighbors) = cache.get(&(room.name, -1, direction)) {
        // CACHE_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return neighbors.clone();
    }
    // CACHE_MISSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    let room_splat = I64Vec2::splat(room.size);

    let start = match direction {
        Direction::Right => (i64vec2(0, room.size / 2), direction),
        Direction::Up => (i64vec2(room.size / 2, room.size - 1), direction),
        Direction::Left => (i64vec2(room.size - 1, room.size / 2), direction),
        Direction::Down => (i64vec2(room.size / 2, 0), direction),
    };
    let all_path = dijkstra_all(&start, |(pos, dir)| {
        // if the new position is outside the room, we found an exit
        // (we could have stopped one step earlier, when we where in the exiting "gate" and skip one iteration of
        // the algorithm, but doing this way is more convenient (includes the cost of transition to the next room),
        // matches the code for the recursive case, and the cost is amortized since we'll mostly be using the cache)
        if pos.cmplt(I64Vec2::ZERO).any() || pos.cmpge(room_splat).any() {
            return vec![];
        }

        let neighbors = [
            Direction::Right,
            Direction::Down,
            Direction::Left,
            Direction::Up,
        ]
        .into_iter()
        .filter(|new_dir| *new_dir != dir.opposite())
        .map(|new_dir| (*pos + new_dir, new_dir))
        .filter(|(pos, _)| {
            room.mundane
                .get(pos.y as usize)
                .and_then(|row| row.get(pos.x as usize))
                .is_none_or(|cell| *cell == Cell::Floor)
        })
        .map(|pos| (pos, 1_usize))
        .collect_vec();
        neighbors
    });

    let neighbors = all_path
        .into_iter()
        .filter(|((pos, _), _)| pos.cmplt(I64Vec2::ZERO).any() || pos.cmpge(room_splat).any())
        .inspect(|((pos, dir), _)| {
            // Expect the exit to be in the middle of the room (per simplifying assumption)
            debug_assert!(
                match dir {
                    Direction::Right => *pos == i64vec2(room.size, room.size / 2),
                    Direction::Down => *pos == i64vec2(room.size / 2, room.size),
                    Direction::Left => *pos == i64vec2(-1, room.size / 2),
                    Direction::Up => *pos == i64vec2(room.size / 2, -1),
                },
                "result: ({pos},{dir})"
            );
        })
        .map(|((_, dir), (_, cost))| (dir, cost))
        .collect_vec();

    cache.insert((room.name, -1, direction), neighbors.clone());
    neighbors
}

fn get_recursive_neighbors(
    cache: &mut Cache,
    rooms: &mut FxHashMap<char, Box<Room>>,
    name: char,
    direction: Direction,
    depth: i8,
) -> Vec<(Direction, usize)> {
    let room = rooms.get(&name).unwrap().clone();
    let room_splat = I64Vec2::splat(room.size);

    if let Some(neighbors) = cache.get(&(name, depth, direction)) {
        // CACHE_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return neighbors.clone();
    }
    // CACHE_MISSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    let start = match direction {
        Direction::Right => (i64vec2(0, room.size / 2), direction),
        Direction::Down => (i64vec2(room.size / 2, 0), direction),
        Direction::Left => (i64vec2(room.size - 1, room.size / 2), direction),
        Direction::Up => (i64vec2(room.size / 2, room.size - 1), direction),
    };
    let all_path = dijkstra_all(&start, |(pos, dir)| {
        // if the new position is outside the room, we found an exit
        if pos.cmplt(I64Vec2::ZERO).any() || pos.cmpge(room_splat).any() {
            return vec![];
        }

        let subname = room
            .recursive
            .get(pos.y as usize)
            .and_then(|row| row.get(pos.x as usize).copied())
            .unwrap();
        let neighbors = if depth == 0 {
            get_mundane_neighbors(cache, rooms, subname, *dir)
        } else {
            get_recursive_neighbors(cache, rooms, subname, *dir, depth - 1)
        };
        // remap pos from subroom to room coordinates
        neighbors
            .into_iter()
            .map(|(new_dir, cost)| ((*pos + new_dir, new_dir), cost))
            .collect()
    });

    // Only return the end position / drop all the intermediate pos
    let neighbors = all_path
        .into_iter()
        .filter(|((pos, _), _)| pos.cmplt(I64Vec2::ZERO).any() || pos.cmpge(room_splat).any())
        .inspect(|((pos, dir), _)| {
            // Expect the exit to be in the middle of the room (per simplifying assumption)
            debug_assert!(match dir {
                Direction::Right => *pos == i64vec2(room.size, room.size / 2),
                Direction::Down => *pos == i64vec2(room.size / 2, room.size),
                Direction::Left => *pos == i64vec2(-1, room.size / 2),
                Direction::Up => *pos == i64vec2(room.size / 2, -1),
            })
        })
        .map(|((_, dir), (_, cost))| (dir, cost))
        .collect_vec();

    cache.insert((name, depth, direction), neighbors.clone());

    neighbors
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;
    // cspell:enable

    #[rstest]
    #[case(&INPUT_SAMPLE[1..], 0, 40)]
    #[case(&INPUT_SAMPLE[1..], 8, 19472200)]
    fn sample(#[case] input: &[u8], #[case] depth: i8, #[case] expected: usize) {
        let rooms = parse(None, input).unwrap();
        assert_eq!(process(rooms, depth).unwrap(), expected);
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
