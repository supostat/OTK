use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::callee_name::written_name;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::raised_error::RaisedError;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_text::type_text_among;

pub fn undeclared_errors(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
) -> Vec<Diagnostic> {
    let mut found = errors_of_conditions(parsed, &declaration.body);
    match declaration.id {
        Some(function) => {
            found.extend(missing_errors(
                names,
                types,
                parsed,
                function,
                &declaration.body,
            ));
        }
        None => found.extend(failures_of_a_test(parsed, &declaration.body)),
    }
    found
}

fn errors_of_conditions(parsed: &ParsedSource, body: &BodyFacts) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for failure in &body.failures {
        if failure.is_in_condition {
            found.push(undeclared(
                parsed,
                failure.offset,
                String::from("a condition cannot fail: give `false` in place of the `fail`"),
            ));
        }
    }
    for call in &body.calls {
        if let Some(mark) = call.propagation()
            && call.is_in_condition
            && !call.fails.is_empty()
        {
            let name = written_name(parsed, call.written_callee);
            found.push(undeclared(
                parsed,
                mark.offset,
                format!(
                    "a condition cannot fail: look at the error of `{name}` with `match try {name}(...)`"
                ),
            ));
        }
    }
    found
}

fn failures_of_a_test(parsed: &ParsedSource, body: &BodyFacts) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for failure in &body.failures {
        found.push(undeclared(
            parsed,
            failure.offset,
            String::from(
                "a test has no `fails`: end it with `assert` or `panic` in place of the `fail`",
            ),
        ));
    }
    found
}

fn missing_errors(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    function: DeclarationId,
    body: &BodyFacts,
) -> Option<Diagnostic> {
    let declared = types.declared.errors_of(function);
    if declared.contains(&TypeArena::UNKNOWN) {
        return None;
    }
    let mut known: BTreeSet<CheckedTypeId> = declared.iter().copied().collect();
    let mut missing = Vec::new();
    for raised in body.raised_errors() {
        if !types.holds_invalid_type(raised.error) && known.insert(raised.error) {
            missing.push(raised);
        }
    }
    let first = missing.first()?;
    let known: Vec<CheckedTypeId> = known.into_iter().collect();
    let text_of = |raised: &RaisedError| {
        let arena = &types.declared.arena;
        format!("`{}`", type_text_among(arena, names, raised.error, &known))
    };
    let function = &names.declared(function).name;
    let error = text_of(first);
    let way = match first.propagated_from {
        Some(call) => {
            let callee = written_name(parsed, call.written_callee);
            format!("propagates {error} from `{callee}`")
        }
        None => format!("fails with {error}"),
    };
    let mut message =
        format!("`{function}` {way} but {error} is not listed in `fails` of its @spec");
    let mut others: Vec<String> = missing[1..].iter().map(text_of).collect();
    if !others.is_empty() {
        others.sort();
        message = format!("{message}; `fails` also lacks {}", others.join(", "));
    }
    Some(undeclared(parsed, first.offset, message))
}

fn undeclared(parsed: &ParsedSource, offset: usize, message: String) -> Diagnostic {
    Diagnostic::at(
        &parsed.source,
        DiagnosticCode::ErrorNotDeclared,
        offset,
        message,
    )
}
