use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use winnow::{
    LocatingSlice,
    ascii::line_ending,
    combinator::{dispatch, empty, fail, repeat, separated, terminated, trace},
    error::ContextError,
    prelude::*,
    token::any,
};

use crate::{Cell, Region};

type ParseInput<'a> = LocatingSlice<&'a winnow::BStr>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<Vec<Region>> {
    let input = LocatingSlice::new(content.into());
    let result = trace(
        "parser",
        // `repeat_till(... eof)`, because if there is an error, `repeat` will just assume it was the end of
        // the repetition and backtrack to the beginning of the line, and let the next parser continue from there (or
        // fail there is no more parsers)
        // Alternative: use `cut_err` to force any error in `parse_line` to abort parsing
        separated(1.., region, line_ending),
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

fn region(input: &mut ParseInput) -> ParseResult<Region> {
    trace(
        "region",
        terminated(
            separated(1.., row, line_ending).map(|data: Vec<Vec<Cell>>| {
                let height = data.len();
                let width = data[0].len();
                Region {
                    width,
                    height,
                    data,
                }
            }),
            line_ending,
        ),
    )
    .parse_next(input)
}

fn row(input: &mut ParseInput) -> ParseResult<Vec<Cell>> {
    trace("row", repeat(1.., cell)).parse_next(input)
}

fn cell(input: &mut ParseInput) -> ParseResult<Cell> {
    trace(
        "cell",
        dispatch!(any;
                b'.' => empty.value(Cell::Space),
                b'#' => empty.value(Cell::Wall),
                b'@' => empty.value(Cell::Robot),
                b'S' => empty.value(Cell::Shelter),
                _ => fail,
        ),
    )
    .parse_next(input)
}
