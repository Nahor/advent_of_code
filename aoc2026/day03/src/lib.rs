use std::fmt::Debug;

pub mod parse;
pub mod part1;
pub mod part2;
pub mod part2_segment;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plot {
    Ground,
    Tree,
}

impl From<Plot> for &'static str {
    fn from(value: Plot) -> Self {
        match value {
            Plot::Ground => ".",
            Plot::Tree => "#",
        }
    }
}
