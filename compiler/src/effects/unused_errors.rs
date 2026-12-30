use std::collections::BTreeSet;

use crate::diagnostic::Diagnostic;
use crate::diagnostic_code::DiagnosticCode;
use crate::effects::call_graph::declarations_called_without_try;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::function_group::FunctionGroup;
use crate::effects::function_groups::FunctionGroups;
use crate::effects::name_use::NameUse;
use crate::effects::removal_fix::fix_of_remaining_names;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::span::Span;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::function::Function;
use crate::syntax::specification_key::SpecificationKey;
use crate::syntax::test_block::TestBlock;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::program_types::ProgramTypes;

pub fn groups_by_errors(
    types: &ProgramTypes,
    facts: &[DeclarationFacts],
) -> FunctionGroups<CheckedTypeId> {
    let called = declarations_called_without_try(facts);
    let declared_by = |function| types.declared.errors_of(function).to_vec();
    FunctionGroups::of(facts, &called, declared_by, |declaration| {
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
        (DeclarationKind::Function(function), Some(id)) => needless_names(
            names,
            types,
            parsed,
            function,
            declaration.position,
            id,
            group,
        ),
        (DeclarationKind::Test(test), _) => {
            Vec::from_iter(errors_of_a_test(parsed, test, declaration.position))
        }
        _ => Vec::new(),
    }
}

fn errors_of_a_test(
    parsed: &ParsedSource,
    test: &TestBlock,
    position: usize,
) -> Option<Diagnostic> {
    let first = test.specification.as_ref()?.error_names().first()?;
    let message = "a test has no `fails`: an error that `?` propagates fails it";
    let mut diagnostic = unused(parsed, *first, String::from(message));
    diagnostic.fix =
        fix_of_remaining_names(parsed, position, SpecificationKey::Fails, BTreeSet::new());
    Some(diagnostic)
}

fn needless_names(
    names: &ProgramNames,
    types: &ProgramTypes,
    parsed: &ParsedSource,
    function: &Function,
    position: usize,
    id: DeclarationId,
    group: &FunctionGroup<CheckedTypeId>,
) -> Vec<Diagnostic> {
    let declared = types.declared.errors_of(id);
    let mut written = BTreeSet::new();
    let mut found = Vec::new();
    for (name, error) in function.error_names().iter().zip(declared) {
        let is_repeated = !written.insert(*error);
        let error_name = parsed.source.text_of(*name);
        let is_used = group.uses(error);
        let message = match (is_used, is_repeated) {
            (true, true) => format!("`{error_name}` is written twice in `fails`: remove this one"),
            (false, false) if group.first_with(error) == Some(id) => {
                message_about(names, id, group, *error, error_name)
            }
            _ => continue,
        };
        let mut diagnostic = unused(parsed, *name, message);
        let mut remaining = parsed.source.texts_of(function.error_names());
        if !is_used {
            remaining.remove(error_name);
        }
        let key = SpecificationKey::Fails;
        diagnostic.fix = fix_of_remaining_names(parsed, position, key, remaining);
        found.push(diagnostic);
    }
    found
}

fn message_about(
    names: &ProgramNames,
    function: DeclarationId,
    group: &FunctionGroup<CheckedTypeId>,
    error: CheckedTypeId,
    error_name: &str,
) -> String {
    let name = &names.declared(function).name;
    if group.is_declared_by_several(&error) {
        return format!(
            "{} only pass `{error_name}` to each other, and nothing raises it: remove it from `fails` of each",
            group.functions_with(names, &error)
        );
    }
    if group.is_passed_by(Some(function), &error) {
        format!(
            "`{name}` only passes `{error_name}` to itself, and nothing raises it: remove it from `fails`"
        )
    } else {
        format!("`{name}` never fails with `{error_name}`: remove it from `fails`")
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
