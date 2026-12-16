use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use rustc_hash::FxHashMap;
use smartstring::{Compact, SmartString};
use winnow::{
    LocatingSlice,
    ascii::{alpha1, dec_int, line_ending},
    combinator::{alt, delimited, eof, repeat, separated_pair, terminated, trace},
    error::ContextError,
    prelude::*,
    token::take_while,
};

use crate::Instruction;

type ParseInput<'a> = LocatingSlice<&'a winnow::BStr>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(
    filename: Option<String>,
    content: &[u8],
) -> Result<FxHashMap<SmartString<Compact>, Vec<Instruction>>> {
    let input = LocatingSlice::new(winnow::BStr::new(content));
    let result = trace(
        "parser",
        // `repeat_till(... eof)`, because if there is an error, `repeat` will just assume it was the end of
        // the repetition and backtrack to the beginning of the line, and let the next parser continue from there (or
        // fail there is no more parsers)
        // Alternative: use `cut_err` to force any error in `parse_line` to abort parsing
        repeat(1.., terminated(parse_line, alt((line_ending, eof)))).fold(
            || FxHashMap::<SmartString<Compact>, Vec<Instruction>>::default(),
            |mut map, (node, instruction)| {
                map.entry(node).or_default().push(instruction);
                map
            },
        ),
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

fn parse_line(input: &mut ParseInput) -> ParseResult<(SmartString<Compact>, Instruction)> {
    trace(
        "parse_line",
        separated_pair(
            string,
            (whitespace0, b"is", whitespace0),
            alt((
                (b"at", whitespace0, number, b",", number)
                    .map(|(_, _, x, _, y)| Instruction::At { x, y }),
                (
                    b"between",
                    whitespace0,
                    string,
                    whitespace0,
                    b"and",
                    whitespace0,
                    string,
                )
                    .map(|(_, _, left, _, _, _, right)| Instruction::Between { left, right }),
                (
                    number,
                    whitespace0,
                    b",",
                    whitespace0,
                    number,
                    whitespace0,
                    b"from",
                    whitespace0,
                    string,
                )
                    .map(|(dx, _, _, _, dy, _, _, _, other)| Instruction::From {
                        other,
                        dx,
                        dy,
                    }),
            )),
        ),
    )
    .parse_next(input)
}

fn number(input: &mut ParseInput) -> ParseResult<i64> {
    trace(
        "number",
        delimited(
            whitespace0,
            alt((
                b"+0".value(0), // not supported by `dec_int`
                b"-0".value(0), // not supported by `dec_int`
                dec_int.context(winnow::error::StrContext::Expected(
                    winnow::error::StrContextValue::Description("number"),
                )),
            )),
            whitespace0,
        ),
    )
    .parse_next(input)
}

fn string(input: &mut ParseInput) -> ParseResult<SmartString<Compact>> {
    trace("string", alpha1.map(|s| String::from_utf8_lossy(s).into())).parse_next(input)
}

fn whitespace0(input: &mut ParseInput) -> ParseResult<()> {
    trace("whitespace", take_while(0.., [' ', '\t']).void()).parse_next(input)
}
