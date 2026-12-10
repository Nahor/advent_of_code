pub mod parse;
pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    Maybe,
    Yes,
    No,
}

#[derive(Debug, Clone, Copy)]
pub struct Traces {
    above: Trace,
    right: Trace,
    below: Trace,
    left: Trace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Blocked,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Cell {
    fn to_char(&self) -> char {
        match self {
            Self::Blocked => '⬤',
            Self::Damaged => '·',
            Self::Vertical => '│',
            Self::Horizontal => '─',
            Self::BelowRight => '╭',
            Self::BelowLeft => '╮',
            Self::AboveRight => '╰',
            Self::AboveLeft => '╯',
        }
    }

    fn cost(&self) -> usize {
        match self {
            Self::Blocked => 0,
            Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::BelowRight => 5,
            Self::BelowLeft => 7,
            Self::AboveRight => 11,
            Self::AboveLeft => 13,
        }
    }

    fn traces(&self) -> Traces {
        match self {
            Cell::Blocked => Traces {
                above: Trace::No,
                right: Trace::No,
                below: Trace::No,
                left: Trace::No,
            },
            Cell::Damaged => Traces {
                above: Trace::Maybe,
                right: Trace::Maybe,
                below: Trace::Maybe,
                left: Trace::Maybe,
            },
            Cell::Vertical => Traces {
                above: Trace::Yes,
                right: Trace::No,
                below: Trace::Yes,
                left: Trace::No,
            },
            Cell::Horizontal => Traces {
                above: Trace::No,
                right: Trace::Yes,
                below: Trace::No,
                left: Trace::Yes,
            },
            Cell::BelowRight => Traces {
                above: Trace::No,
                right: Trace::Yes,
                below: Trace::Yes,
                left: Trace::No,
            },
            Cell::BelowLeft => Traces {
                above: Trace::No,
                right: Trace::No,
                below: Trace::Yes,
                left: Trace::Yes,
            },
            Cell::AboveRight => Traces {
                above: Trace::Yes,
                right: Trace::Yes,
                below: Trace::No,
                left: Trace::No,
            },
            Cell::AboveLeft => Traces {
                above: Trace::Yes,
                right: Trace::No,
                below: Trace::No,
                left: Trace::Yes,
            },
        }
    }

    pub fn update_from_traces(&mut self, traces: Traces) -> bool {
        let Some(mut possibilities) = self.get_possibilities(traces) else {
            return false;
        };

        let Some(new_cell) = possibilities.pop() else {
            // When updating, we should always have some options. If not
            // It means a dead-end and an intersection
            panic!("invalid grid");
        };

        if !possibilities.is_empty() {
            // we have more possibilities than the one we just popped => trace is ambiguous
            return false;
        }

        if *self != new_cell {
            *self = new_cell;
            true
        } else {
            false
        }
    }

    // None: means cell is set
    // Some: list of possibilities
    //   Some(vec![]): invalid configuration (dead-end, or T-intersection)
    pub fn get_possibilities(&mut self, traces: Traces) -> Option<Vec<Cell>> {
        if *self != Self::Damaged {
            return None;
        }

        let count = (traces.above == Trace::Yes) as u32
            + (traces.right == Trace::Yes) as u32
            + (traces.below == Trace::Yes) as u32
            + (traces.left == Trace::Yes) as u32;
        if count >= 3 {
            // T or cross intersection required
            return Some(vec![]);
        }

        let mut possibilities = vec![
            Cell::Vertical,
            Cell::Horizontal,
            Cell::BelowRight,
            Cell::BelowLeft,
            Cell::AboveRight,
            Cell::AboveLeft,
        ];
        match traces.above {
            Trace::Maybe => (),
            Trace::Yes => possibilities
                .retain_mut(|c| matches!(c, Cell::Vertical | Cell::AboveLeft | Cell::AboveRight)),
            Trace::No => possibilities
                .retain_mut(|c| !matches!(c, Cell::Vertical | Cell::AboveLeft | Cell::AboveRight)),
        }
        match traces.right {
            Trace::Maybe => (),
            Trace::Yes => possibilities.retain_mut(|c| {
                matches!(c, Cell::Horizontal | Cell::BelowRight | Cell::AboveRight)
            }),
            Trace::No => possibilities.retain_mut(|c| {
                !matches!(c, Cell::Horizontal | Cell::BelowRight | Cell::AboveRight)
            }),
        }
        match traces.below {
            Trace::Maybe => (),
            Trace::Yes => possibilities
                .retain_mut(|c| matches!(c, Cell::Vertical | Cell::BelowRight | Cell::BelowLeft)),
            Trace::No => possibilities
                .retain_mut(|c| !matches!(c, Cell::Vertical | Cell::BelowRight | Cell::BelowLeft)),
        }
        match traces.left {
            Trace::Maybe => (),
            Trace::Yes => possibilities
                .retain_mut(|c| matches!(c, Cell::Horizontal | Cell::BelowLeft | Cell::AboveLeft)),
            Trace::No => possibilities
                .retain_mut(|c| !matches!(c, Cell::Horizontal | Cell::BelowLeft | Cell::AboveLeft)),
        }
        Some(possibilities)
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}
