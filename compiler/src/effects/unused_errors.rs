use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_graph::declarations_with_propagated_errors;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::function_group::FunctionGroup;
use crate::effects::name_use::NameUse;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::function::Function;
use crate::syntax::test_block::TestBlock;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;

pub fn groups_by_errors(facts: &[DeclarationFacts]) -> Vec<FunctionGroup<CheckedTypeId>> {
    let called = declarations_with_propagated_errors(facts);
    FunctionGroup::all_in(facts, &called, |declaration| {
        let mut uses = Vec::new();
        for raised in declaration.body.raised_errors() {
            uses.push(NameUse {
                name: raised.error,
                callee: raised.propagated_from.map(|call| call.callee),
            });
        }
        uses
    })
}

pub fn unused_errors(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    declaration: &DeclarationFacts,
    group: &FunctionGroup<CheckedTypeId>,
) -> Vec<Diagnostic> {
    match (
        &parsed.tree.declarations[declaration.position].kind,
        declaration.id,
    ) {
        (DeclarationKind::Function(function), Some(id)) => {
            needless_names(names, types, parsed, function, id, group)
        }
        (DeclarationKind::Test(test), _) => Vec::from_iter(errors_of_a_test(parsed, test)),
        _ => Vec::new(),
    }
}

fn errors_of_a_test(parsed: &ParsedSource, test: &TestBlock) -> Option<Diagnostic> {
    let first = test.specification.as_ref()?.error_names().first()?;
    let message = "a test has no `fails`: an error that `?` propagates fails it";
    Some(unused(parsed, *first, String::from(message)))
}

fn needless_names(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    function: &Function,
    id: DeclarationId,
    group: &FunctionGroup<CheckedTypeId>,
) -> Vec<Diagnostic> {
    let is_first_of_group = group.starts_with(Some(id));
    let declared = types.declared.errors_of(id);
    let mut written = BTreeSet::new();
    let mut found = Vec::new();
    for (name, error) in function.error_names().iter().zip(declared) {
        let is_repeated = !written.insert(*error);
        let error_name = parsed.source.text_of(*name);
        let message = match (group.uses(error), is_repeated) {
            (true, true) => format!("`{error_name}` is written twice in `fails`: remove this one"),
            (false, false) if is_first_of_group => message_about(names, id, group, error_name),
            _ => continue,
        };
        found.push(unused(parsed, *name, message));
    }
    found
}

fn message_about(
    names: &ProgramNames,
    function: DeclarationId,
    group: &FunctionGroup<CheckedTypeId>,
    error: &str,
) -> String {
    let name = &names.declared(function).name;
    if group.functions.len() > 1 {
        return format!(
            "{} only pass `{error}` to each other, and nothing raises it: remove it from `fails` of each",
            group.text(names)
        );
    }
    if group.passes_names_to_itself {
        format!(
            "`{name}` only passes `{error}` to itself, and nothing raises it: remove it from `fails`"
        )
    } else {
        format!("`{name}` never fails with `{error}`: remove it from `fails`")
    }
}

fn unused(parsed: &ParsedSource, name: Span, message: String) -> Diagnostic {
    Diagnostic::at(
        &parsed.source,
        DiagnosticCode::UnusedError,
        name.start,
        message,
    )
}
