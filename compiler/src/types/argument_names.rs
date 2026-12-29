use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::parsed_source::ParsedSource;
use crate::source_file::{BLANKS, SourceFile};
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::types::signature::Signature;
use crate::types::type_check::TypeCheck;

pub fn check_argument_names(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    signature: &Signature,
    arguments: &[Argument],
) {
    for (index, argument) in arguments.iter().enumerate() {
        let Some(name) = &signature.parameters[index].name_of_argument else {
            check_argument_without_a_name(check, parsed, argument);
            continue;
        };
        match argument.label {
            None => report_missing_name(check, parsed, signature, name, argument),
            Some(label) if parsed.source.text_of(label) == name => {}
            Some(label) => {
                report_wrong_name(check, parsed, name, label);
                return;
            }
        }
    }
}

pub fn count_before_a_wrong_name(
    parsed: &ParsedSource,
    signature: &Signature,
    arguments: &[Argument],
) -> usize {
    for (index, argument) in arguments.iter().enumerate() {
        if let Some(name) = &signature.parameters[index].name_of_argument
            && let Some(label) = argument.label
            && parsed.source.text_of(label) != name
        {
            return index;
        }
    }
    arguments.len()
}

pub fn check_argument_without_a_name(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    argument: &Argument,
) {
    let source = &parsed.source;
    let Some(label) = argument.label else {
        return;
    };
    check.report_with_fix(
        source,
        DiagnosticCode::WrongArgumentName,
        label.start,
        format!(
            "this argument takes no name, found `{}`: names are written from the second argument on, for functions with three or more parameters",
            source.text_of(label)
        ),
        fix_without_the_name(source, argument, label),
    );
}

fn fix_without_the_name(source: &SourceFile, argument: &Argument, label: Span) -> Option<Fix> {
    let written = first_line_of(source, argument.span);
    let after_the_name = Span {
        start: label.end,
        end: written.end,
    };
    let after_the_name = source.text_of(after_the_name).trim_start_matches(BLANKS);
    let value = after_the_name.strip_prefix(':')?;
    Fix::of_single_occurrence(source, written, value.trim_start_matches(BLANKS))
}

fn first_line_of(source: &SourceFile, span: Span) -> Span {
    let first_line = Span {
        start: span.start,
        end: span.end.min(source.line_end(span.start)),
    };
    let text = source.text_without_trailing_blanks(first_line);
    Span {
        start: span.start,
        end: span.start + text.len(),
    }
}

fn report_missing_name(
    check: &mut TypeCheck,
    parsed: &ParsedSource,
    signature: &Signature,
    name: &str,
    argument: &Argument,
) {
    let source = &parsed.source;
    let start = argument.span.start;
    let written = first_line_of(source, argument.span);
    let named = format!("{name}: {}", source.text_of(written));
    check.report_with_fix(
        source,
        DiagnosticCode::WrongArgumentName,
        start,
        format!(
            "this argument needs its name, `{name}: ...`, because `{}` has {} parameters",
            signature.name,
            signature.parameters.len()
        ),
        Fix::of_single_occurrence(source, written, &named),
    );
}

fn report_wrong_name(check: &mut TypeCheck, parsed: &ParsedSource, name: &str, label: Span) {
    check.report(
        &parsed.source,
        DiagnosticCode::WrongArgumentName,
        label.start,
        format!(
            "expected the name `{name}`, found `{}`: arguments stand in the order of the parameters",
            parsed.source.text_of(label)
        ),
    );
}
