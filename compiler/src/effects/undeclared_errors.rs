use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::body_facts::BodyFacts;
use crate::effects::callee_name::written_name;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::function_group::FunctionGroup;
use crate::effects::import_fix::fix_of_import;
use crate::effects::plain_name::PlainName;
use crate::effects::raised_error::RaisedError;
use crate::effects::reaching_names::ReachingNames;
use crate::effects::set_fix::fix_of_set;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::specification_key::SpecificationKey;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;
use crate::types::type_text::type_text_among;

pub fn undeclared_errors(
    names: &ProgramNames,
    types: &ProgramTypes,
    effects: &DeclaredEffects,
    reaching_errors: &ReachingNames<CheckedTypeId>,
    group: &FunctionGroup<CheckedTypeId>,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
) -> Vec<Diagnostic> {
    let mut found = errors_of_conditions(effects, reaching_errors, parsed, &declaration.body);
    match declaration.id {
        Some(function) => found.extend(missing_errors(
            names,
            types,
            reaching_errors,
            group,
            parsed,
            declaration,
            function,
        )),
        None => found.extend(failures_of_a_test(parsed, &declaration.body)),
    }
    found
}

fn errors_of_conditions(
    effects: &DeclaredEffects,
    reaching_errors: &ReachingNames<CheckedTypeId>,
    parsed: &ParsedSource,
    body: &BodyFacts,
) -> Vec<Diagnostic> {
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
            && !reaching_errors.errors_of(call).is_empty()
            && !effects.is_effect_in_a_condition(call)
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
    reaching_errors: &ReachingNames<CheckedTypeId>,
    group: &FunctionGroup<CheckedTypeId>,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
    function: DeclarationId,
) -> Option<Diagnostic> {
    let declared = types.declared.errors_of(function);
    if declared.contains(&TypeArena::UNKNOWN) {
        return None;
    }
    let mut known: BTreeSet<CheckedTypeId> = declared.iter().copied().collect();
    let mut missing = Vec::new();
    for raised in declaration.body.raised_errors() {
        let may_come = raised
            .propagated_from
            .is_none_or(|call| reaching_errors.may_come_from(call.callee, raised.error));
        if may_come
            && group.uses(&raised.error)
            && !types.holds_invalid_type(raised.error)
            && known.insert(raised.error)
        {
            missing.push(raised);
        }
    }
    let first = missing.first()?.offset;
    let known: Vec<CheckedTypeId> = known.into_iter().collect();
    let message = message_about(names, types, parsed, function, &missing, &known);
    let mut diagnostic = undeclared(parsed, first, message);
    let plain_names: Option<Vec<PlainName>> = missing
        .iter()
        .map(|raised| PlainName::of(names, types, declaration.module, raised.error))
        .collect();
    if let Some(plain_names) = plain_names {
        add_fix(&mut diagnostic, parsed, declaration.position, &plain_names);
    }
    Some(diagnostic)
}

fn message_about(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    function: DeclarationId,
    missing: &[RaisedError],
    known: &[CheckedTypeId],
) -> String {
    let text_of = |raised: &RaisedError| {
        let arena = &types.declared.arena;
        format!("`{}`", type_text_among(arena, names, raised.error, known))
    };
    let function = &names.declared(function).name;
    let error = text_of(&missing[0]);
    let way = match missing[0].propagated_from {
        Some(call) => {
            let callee = written_name(parsed, call.written_callee);
            format!("propagates {error} from `{callee}`")
        }
        None => format!("fails with {error}"),
    };
    let message = format!("`{function}` {way} but {error} is not listed in `fails` of its @spec");
    let mut others: Vec<String> = missing[1..].iter().map(text_of).collect();
    if others.is_empty() {
        return message;
    }
    others.sort();
    format!("{message}; `fails` also lacks {}", others.join(", "))
}

fn add_fix(
    diagnostic: &mut Diagnostic,
    parsed: &ParsedSource,
    declaration: usize,
    missing: &[PlainName],
) {
    let missing_import = missing
        .iter()
        .find_map(|plain_name| plain_name.missing_import.as_deref());
    if let Some(path) = missing_import {
        let advice = format!("; first add `import {path}`");
        diagnostic.message.push_str(&advice);
        diagnostic.fix = fix_of_import(parsed, path);
        return;
    }
    let declared = parsed.tree.declarations[declaration].kind.error_names();
    let mut errors = parsed.source.texts_of(declared);
    for plain_name in missing {
        errors.insert(&plain_name.name);
    }
    diagnostic.fix = fix_of_set(parsed, declaration, SpecificationKey::Fails, errors);
}

fn undeclared(parsed: &ParsedSource, offset: usize, message: String) -> Diagnostic {
    Diagnostic::at(
        &parsed.source,
        DiagnosticCode::ErrorNotDeclared,
        offset,
        message,
    )
}
