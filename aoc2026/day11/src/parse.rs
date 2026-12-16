use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use anyhow::{Result, anyhow};
use winnow::{
    LocatingSlice,
    ascii::{dec_int, line_ending},
    combinator::{alt, dispatch, eof, fail, opt, preceded, repeat_till, terminated, trace},
    error::ContextError,
    prelude::*,
    token::any,
};

use crate::{Condition, Instruction, Operator};

type ParseInput<'a> = LocatingSlice<&'a winnow::BStr>;
type ParseResult<T> = ModalResult<T, ContextError>;

pub fn parse(filename: Option<String>, content: &[u8]) -> Result<Vec<Instruction>> {
    let input = LocatingSlice::new(content.into());
    let result = trace(
        "parser",
        // `repeat_till(... eof)`, because if there is an error, `repeat` will just assume it was the end of
        // the repetition and backtrack to the beginning of the line, and let the next parser continue from there (or
        // fail there is no more parsers)
        // Alternative: use `cut_err` to force any error in `parse_line` to abort parsing
        repeat_till(1.., terminated(instruction, alt((line_ending, eof))), eof).map(|(v, _eof)| v),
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

fn instruction(input: &mut ParseInput) -> ParseResult<Instruction> {
    trace(
        "instruction",
        (
            preceded(
                b"acc = ",
                alt((
                    preceded(b"acc + ", number).map(|operand| Instruction {
                        op: Operator::Add(operand),
                        condition: None,
                    }),
                    terminated(number, b" - acc").map(|operand| Instruction {
                        op: Operator::Sub(operand),
                        condition: None,
                    }),
                )),
            ),
            opt(conditional),
        )
            .map(|(mut instruction, condition)| {
                instruction.condition = condition;
                instruction
            }),
    )
    .parse_next(input)
}

fn number(input: &mut ParseInput) -> ParseResult<isize> {
    trace(
        "parse_number",
        dec_int.context(winnow::error::StrContext::Expected(
            winnow::error::StrContextValue::Description("number"),
        )),
    )
    .parse_next(input)
}

fn conditional(input: &mut ParseInput) -> ParseResult<Condition> {
    trace(
        "conditional",
        preceded(
            b" if acc ",
            dispatch!(any;
                b'>' => preceded(b' ', number).map(Condition::Greater),
                b'<' => preceded(b' ', number).map(Condition::Less),
                _ => fail.context(winnow::error::StrContext::Expected(
                    winnow::error::StrContextValue::Description("< or >"),
                ))
            ),
        ),
    )
    .parse_next(input)
}
