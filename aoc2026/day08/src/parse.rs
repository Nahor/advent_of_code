use std::ops::Range;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use bstr::{BString, ByteSlice};
use num::{FromPrimitive, PrimInt, cast::AsPrimitive};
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
    // parse_winnow(filename, content)
    parse_raw(filename, content)
}

pub fn parse_raw(_filename: Option<String>, content: &[u8]) -> Result<(BString, Range<usize>)> {
    let mut iter = content.lines();

    const SEED_PREFIX: &[u8] = b"Seed: ";
    let seed_str = iter.next().ok_or(anyhow!("missing seed"))?;
    seed_str
        .starts_with(SEED_PREFIX)
        .ok_or(anyhow!("expected seed prefix"))?;
    let seed = BString::from(&seed_str[SEED_PREFIX.len()..]);

    const START_PREFIX: &[u8] = b"Password start: ";
    let start_str = iter.next().ok_or(anyhow!("missing password start"))?;
    start_str
        .starts_with(START_PREFIX)
        .ok_or(anyhow!("expected password start prefix"))?;
    let start = bstr2int::<usize>(&start_str[START_PREFIX.len()..]);

    const LENGTH_PREFIX: &[u8] = b"Password length: ";
    let length_str = iter.next().ok_or(anyhow!("missing password length"))?;
    length_str
        .starts_with(LENGTH_PREFIX)
        .ok_or(anyhow!("expected password length prefix"))?;
    let length = bstr2int::<usize>(&length_str[LENGTH_PREFIX.len()..]);

    Ok((seed, (start - 1)..(start - 1 + length)))
}

fn bstr2int<T>(str: &[u8]) -> T
where
    T: 'static + PrimInt + FromPrimitive,
    u8: AsPrimitive<T>,
{
    str.iter()
        .take_while(|b| b.is_ascii_digit())
        .map(|b| (b - b'0').as_())
        .fold(T::zero(), |acc, d| acc * 10.as_() + d)
}

pub fn parse_winnow(filename: Option<String>, content: &[u8]) -> Result<(BString, Range<usize>)> {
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
