use std::fmt::Display;

pub mod parse;
pub mod part1;
pub mod part1_vecdeque;
pub mod part2;
pub mod part2_single_map;
pub mod part2_vecdeque;

type IButton = usize;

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
    let substitute = |digit| if digit == a { b } else { digit };
    if value < 10 {
        substitute(value)
    } else {
        let upper = value / 10;
        let lower = value % 10;
        replace(upper, a, b) * 10 + substitute(lower)
    }
}

fn dec2oct(value: IButton) -> IButton {
    if value < 8 {
        value
    } else {
        let upper = value / 8;
        let lower = value % 8;
        dec2oct(upper) * 10 + lower
    }
}
