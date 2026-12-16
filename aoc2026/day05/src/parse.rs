use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use winnow::{
    BStr, LocatingSlice,
    ascii::line_ending,
    combinator::{alt, cut_err, eof, preceded, repeat, separated_pair, terminated, trace},
    error::ContextError,
    prelude::*,
    token::{one_of, take_while},
};

use crate::{Button, IButton};

type ParseInput<'a> = LocatingSlice<&'a BStr>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<Vec<Button>> {
    let content = BStr::new(content);
    let input = LocatingSlice::new(content);
    let result = trace(
        "parser",
        // `repeat_till(... eof)`, because if there is an error, `repeat` will just assume it was the end of
        // the repetition and backtrack to the beginning of the line, and let the next parser continue from there (or
        // fail there is no more parsers)
        // Alternative: use `cut_err` to force any error in `parse_line` to abort parsing
        terminated(parse_line, alt((line_ending, eof))),
    )
    .parse(input);

    // Format the error
    result.map_err(|err| {
        let report = &[Level::ERROR.primary_title("parsing error").element(
            Snippet::source(String::from_utf8_lossy(content))
                .path(filename)
                .annotation(
                    AnnotationKind::Primary
                        .span(err.char_span())
                        .label(err.inner().to_string()),
                ),
        )];

        let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
        let err_str = renderer.render(report);
        anyhow!(err_str)
    })
}

fn parse_line(input: &mut ParseInput) -> ParseResult<Vec<Button>> {
    trace(
        "parse_line",
        repeat(0.., (whitespace0, parse_button).map(|(_, v)| v)),
    )
    .parse_next(input)
}

fn parse_button(input: &mut ParseInput) -> ParseResult<Button> {
    trace(
        "parse_button",
        preceded(
            b'[',
            cut_err(terminated(
                alt((
                    separated_pair(digit, b"->", digit)
                        .map(|(start, end)| Button::Replace(start, end)),
                    digit.map(Button::Append),
                    preceded(b'*', digit).map(Button::Multiply),
                    preceded(b'/', digit).map(Button::Divide),
                    b"oct".value(Button::Octal),
                    b"bksp".value(Button::Backspace),
                )),
                b']',
            )),
        ),
    )
    .parse_next(input)
}

fn digit(input: &mut ParseInput) -> ParseResult<IButton> {
    trace(
        "digit",
        one_of(b'0'..=b'9').map(|digit| (digit - b'0') as IButton),
    )
    .parse_next(input)
}

fn whitespace0(input: &mut ParseInput) -> ParseResult<()> {
    trace("whitespace", take_while(0.., [' ', '\t']).void()).parse_next(input)
}
