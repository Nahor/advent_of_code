use smartstring::{Compact, SmartString};

pub mod parse;
pub mod part1;
pub mod part2;
pub mod part2_gaussian;
pub mod part2_gaussian_map;
pub mod part2_goodlp;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Instruction {
    // ensure `At` is first, so that in a sorted array this is the first answer
    // we get. This avoids iterating over the others if they are not yet solvable.
    At {
        x: i64,
        y: i64,
    },
    From {
        other: SmartString<Compact>,
        dx: i64,
        dy: i64,
    },
    Between {
        left: SmartString<Compact>,
        right: SmartString<Compact>,
    },
}
