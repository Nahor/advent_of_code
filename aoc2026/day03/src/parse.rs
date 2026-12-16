use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use common::position::Grid;
use winnow::{
    LocatingSlice,
    ascii::line_ending,
    combinator::{alt, dispatch, empty, eof, fail, repeat, repeat_till, terminated, trace},
    error::ContextError,
    prelude::*,
    token::any,
};

use crate::Plot;

type ParseInput<'a> = LocatingSlice<&'a [u8]>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<Grid<Plot>> {
    let input = LocatingSlice::new(content);
    let result = trace(
        "parser",
        // `repeat_till(... eof)`, because if there is an error, `repeat` will just assume it was the end of
        // the repetition and backtrack to the beginning of the line, and let the next parser continue from there (or
        // fail there is no more parsers)
        // Alternative: use `cut_err` to force any error in `parse_line` to abort parsing
        repeat_till(1.., terminated(parse_line, alt((line_ending, eof))), eof)
            .map(|(grid, _eof)| grid),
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

fn parse_line(input: &mut ParseInput) -> ParseResult<Vec<Plot>> {
    trace("parse_line", repeat(1.., parse_plot)).parse_next(input)
}

fn parse_plot(input: &mut ParseInput) -> ParseResult<Plot> {
    trace(
        "parse_plot",
        dispatch!(any;
            b'.' => empty.value(Plot::Ground),
            b'#' => empty.value(Plot::Tree),
            _ => fail::<_, Plot, _>
        ),
    )
    .parse_next(input)
}
