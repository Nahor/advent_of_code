use std::range::RangeInclusive;

pub mod parse;
pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add(isize),
    Sub(isize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Less(isize),
    Greater(isize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub op: Operator,
    pub condition: Option<Condition>,
}

pub fn optimize(mut instructions: Vec<Instruction>) -> Vec<Instruction> {
    let mut i = 0;
    while i < instructions.len() - 1 {
        let op1 = instructions[i];
        let op2 = &mut instructions[i + 1];
        if op1.condition.is_some() || op2.condition.is_some() {
            i += 1;
            continue;
        }

        op2.op = match (op1.op, op2.op) {
            (Operator::Add(n1), Operator::Add(n2)) => Operator::Add(n2 + n1),
            (Operator::Add(n1), Operator::Sub(n2)) => Operator::Sub(n2 - n1),
            (Operator::Sub(n1), Operator::Add(n2)) => Operator::Sub(n2 + n1),
            (Operator::Sub(n1), Operator::Sub(n2)) => Operator::Add(n2 - n1),
        };
        instructions.remove(i);
    }

    instructions
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NRange(RangeInclusive<isize>);
impl Ord for NRange {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .start
            .cmp(&other.0.start)
            .then(self.0.last.cmp(&other.0.last))
    }
}

impl NRange {
    pub fn start(&self) -> isize {
        self.0.start
    }
    pub fn last(&self) -> isize {
        self.0.last
    }
    pub fn len(&self) -> isize {
        self.0.last - self.0.start + 1
    }
}

impl std::fmt::Display for NRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}", self.0.start, self.0.last)
    }
}

impl PartialOrd for NRange {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<std::ops::RangeInclusive<isize>> for NRange {
    fn from(range: std::ops::RangeInclusive<isize>) -> Self {
        Self(RangeInclusive::from(range))
    }
}
