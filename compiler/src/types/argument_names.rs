use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::parsed_source::ParsedSource;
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
    let Some(label) = argument.label else {
        return;
    };
    check.report(
        &parsed.source,
        DiagnosticCode::WrongArgumentName,
        label.start,
        format!(
            "this argument takes no name, found `{}`: names are written from the second argument on, for functions with three or more parameters",
            parsed.source.text_of(label)
        ),
    );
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
    let written = source.text_of(argument.span);
    let fix = Fix::of_single_occurrence(
        source,
        source.line_of(start),
        written,
        &format!("{name}: {written}"),
    );
    check.report_with_fix(
        source,
        DiagnosticCode::WrongArgumentName,
        start,
        format!(
            "this argument needs its name, `{name}: ...`, because `{}` has {} parameters",
            signature.name,
            signature.parameters.len()
        ),
        fix,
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
