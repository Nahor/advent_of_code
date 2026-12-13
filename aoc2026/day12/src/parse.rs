use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use rustc_hash::FxHashMap;
use winnow::{
    LocatingSlice,
    ascii::line_ending,
    combinator::{alt, delimited, eof, opt, repeat, seq, terminated, trace},
    error::ContextError,
    prelude::*,
    token::{any, one_of},
};

use crate::{Cell, Room};

type ParseInput<'a> = LocatingSlice<&'a winnow::BStr>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<FxHashMap<char, Box<Room>>> {
    let input = LocatingSlice::new(content.into());
    let result = trace(
        "parser",
        terminated(
            repeat(1.., terminated(room, line_or_eof)).fold(FxHashMap::default, |mut map, room| {
                map.insert(room.name, room);
                map
            }),
            opt(line_ending),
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

fn room(input: &mut ParseInput) -> ParseResult<Box<Room>> {
    trace(
        "room",
        seq!(Room {
            name: delimited(b"Room \"", any, (b"\":", line_ending))
                .try_map(|b: u8| char::try_from(b)),
            _: line_ending,
            recursive: recursive_map,
            _: line_ending,
            mundane: mundane_map,
            _: alt((line_ending, eof)),
            ..Default::default()
        })
        .map(|room| Box::new(room)),
    )
    .parse_next(input)
}

fn recursive_map(input: &mut ParseInput) -> ParseResult<Vec<Vec<char>>> {
    trace(
        "recursive_map",
        repeat(1.., terminated(recursive_line, line_or_eof)),
    )
    .parse_next(input)
}

fn recursive_line(input: &mut ParseInput) -> ParseResult<Vec<char>> {
    trace("recursive_line", repeat(1.., alpha)).parse_next(input)
}

fn mundane_map(input: &mut ParseInput) -> ParseResult<Vec<Vec<Cell>>> {
    trace(
        "mundane_map",
        repeat(1.., terminated(mundane_line, line_or_eof)),
    )
    .parse_next(input)
}

fn mundane_line(input: &mut ParseInput) -> ParseResult<Vec<Cell>> {
    trace("mundane_line", repeat(1.., cell)).parse_next(input)
}

fn cell(input: &mut ParseInput) -> ParseResult<Cell> {
    trace(
        "cell",
        alt((b'#'.value(Cell::Wall), b'.'.value(Cell::Floor))),
    )
    .parse_next(input)
}

fn line_or_eof(input: &mut ParseInput) -> ParseResult<()> {
    trace("line_or_eof", alt((line_ending, eof)).void()).parse_next(input)
}

fn alpha(input: &mut ParseInput) -> ParseResult<char> {
    trace(
        "alpha",
        one_of(('a'..='z', 'A'..='Z', '0'..='9')).try_map(|b: u8| char::try_from(b)),
    )
    .parse_next(input)
}
