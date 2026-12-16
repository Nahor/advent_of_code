use std::fmt::Display;

pub mod parse;
pub mod part1;
pub mod part1_vecdeque;
pub mod part2;
pub mod part2_single_map;
pub mod part2_vecdeque;

type IButton = u32;

#[derive(Debug, Clone, Copy)]
pub enum Button {
    Append(IButton),
    Multiply(IButton),
    Divide(IButton),
    Replace(IButton, IButton),
    Octal,
    Backspace,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(a) => write!(f, "[{a}]")?,
            Button::Multiply(a) => write!(f, "[*{a}]")?,
            Button::Divide(a) => write!(f, "[/{a}]")?,
            Button::Replace(a, b) => write!(f, "[{a}->{b}]")?,
            Button::Octal => write!(f, "[oct]")?,
            Button::Backspace => write!(f, "[bksp]")?,
        }
        Ok(())
    }
}

pub struct ButtonSequence<'a>(&'a [Button]);

impl<'a> Display for ButtonSequence<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for button in self.0 {
            write!(f, "{button}")?;
        }
        Ok(())
    }
}

fn combine(value: IButton, button: Button) -> IButton {
    match button {
        Button::Append(a) => value * 10 + a,
        Button::Multiply(a) => value * a,
        Button::Divide(a) => value / a,
        Button::Replace(a, b) => replace(value, a, b),
        Button::Octal => dec2oct(value),
        Button::Backspace => value / 10,
    }
}

fn replace(value: IButton, a: IButton, b: IButton) -> IButton {
    if value == 0 && a == 0 {
        return b;
    }

    let mut power = 1;
    let mut remain = value;
    let mut new_val = 0;
    while remain > 0 {
        let lower = remain % 10;
        remain /= 10;
        new_val += power * if lower == a { b } else { lower };
        power *= 10;
    }
    new_val
}

fn dec2oct(value: IButton) -> IButton {
    let mut power = 1;
    let mut remain = value;
    let mut new_val = 0;
    while remain > 0 {
        let lower = remain % 8;
        remain /= 8;
        new_val += power * lower;
        power *= 10;
    }
    new_val
}
