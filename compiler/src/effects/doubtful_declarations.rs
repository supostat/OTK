use std::collections::BTreeSet;

use crate::connected_groups::{sources_of, visit_from};
use crate::effects::call_graph::called_declarations;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::modules::module_report::ModuleReport;
use crate::names::declaration_id::DeclarationId;
use crate::types::callee::Callee;
use crate::types::program_types::ProgramTypes;
use crate::types::type_arena::TypeArena;

pub fn doubtful_declarations(
    types: &ProgramTypes,
    facts: &[DeclarationFacts],
    reports: &[ModuleReport],
) -> Vec<bool> {
    let has_no_error = !reports.iter().any(ModuleReport::has_errors);
    if has_no_error && !facts.iter().any(misuses_a_bare_call) {
        return vec![false; facts.len()];
    }
    with_their_callers(facts, |declaration| {
        has_errors(reports, declaration)
            || misuses_a_bare_call(declaration)
            || declares_an_unknown_error(types, declaration)
            || !declaration.body.has_a_value_without_a_type
                && rests_on_something_unknown(types, declaration)
    })
}

pub fn declarations_with_unknown_facts(
    types: &ProgramTypes,
    facts: &[DeclarationFacts],
    reports: &[ModuleReport],
) -> Vec<bool> {
    with_their_callers(facts, |declaration| {
        has_errors(reports, declaration)
            || misuses_a_bare_call(declaration)
            || declares_an_unknown_error(types, declaration)
            || rests_on_something_unknown(types, declaration)
    })
}

fn with_their_callers(
    facts: &[DeclarationFacts],
    is_included: impl Fn(&DeclarationFacts) -> bool,
) -> Vec<bool> {
    let callers = sources_of(&called_declarations(facts));
    let mut is_found = vec![false; facts.len()];
    for (node, declaration) in facts.iter().enumerate() {
        if is_included(declaration) {
            visit_from(node, &callers, &mut is_found);
        }
    }
    is_found
}

fn has_errors(reports: &[ModuleReport], declaration: &DeclarationFacts) -> bool {
    reports[declaration.module.0].has_errors_in(declaration.position)
}

fn misuses_a_bare_call(declaration: &DeclarationFacts) -> bool {
    declaration.body.has_a_misused_bare_call
}

pub fn functions_among(
    facts: &[DeclarationFacts],
    is_included: &[bool],
) -> BTreeSet<DeclarationId> {
    let mut functions = BTreeSet::new();
    for (node, declaration) in facts.iter().enumerate() {
        if is_included[node] {
            functions.extend(declaration.id);
        }
    }
    functions
}

fn declares_an_unknown_error(types: &ProgramTypes, declaration: &DeclarationFacts) -> bool {
    declaration.id.is_some_and(|function| {
        let declared = types.declared.errors_of(function);
        declared.contains(&TypeArena::UNKNOWN)
    })
}

fn rests_on_something_unknown(types: &ProgramTypes, declaration: &DeclarationFacts) -> bool {
    calls_something_unknown(declaration) || fails_with_something_unknown(types, declaration)
}

fn calls_something_unknown(declaration: &DeclarationFacts) -> bool {
    let calls = &declaration.body.calls;
    calls.iter().any(|call| call.callee == Callee::Unknown)
}

fn fails_with_something_unknown(types: &ProgramTypes, declaration: &DeclarationFacts) -> bool {
    let failures = &declaration.body.failures;
    failures
        .iter()
        .any(|failure| types.holds_invalid_type(failure.error))
}
