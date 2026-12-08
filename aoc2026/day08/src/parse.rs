use std::ops::Range;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use bstr::BString;
use winnow::{
    LocatingSlice,
    ascii::{alpha1, dec_uint},
    combinator::{opt, trace},
    error::ContextError,
    prelude::*,
};

type ParseInput<'a> = LocatingSlice<&'a [u8]>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<(BString, Range<usize>)> {
    let input = LocatingSlice::new(content);
    let result = trace(
        "parser",
        ((
            b"Seed: ",
            string,
            b"\nPassword start: ",
            number,
            b"\nPassword length: ",
            number,
            opt(b"\n"),
        ))
            .map(|(_, password, _, start, _, length, _)| {
                (password, (start - 1)..(start + length - 1))
            }),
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

fn number(input: &mut ParseInput) -> ParseResult<usize> {
    trace(
        "number",
        dec_uint.context(winnow::error::StrContext::Expected(
            winnow::error::StrContextValue::Description("number"),
        )),
    )
    .parse_next(input)
}

fn string(input: &mut ParseInput) -> ParseResult<BString> {
    trace("string", alpha1.map(|s| BString::from(s))).parse_next(input)
}
