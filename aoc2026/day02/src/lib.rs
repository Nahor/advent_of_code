pub mod parse;
pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    pub fn next(&mut self, next: Waypoint) -> isize {
        let s_v = *self as isize;
        let n_v = next as isize;
        let d = (n_v - s_v).rem_euclid(6);
        *self = next;
        if d != 0 { d } else { 6 }
    }
}
