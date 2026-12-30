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
    let mut is_doubtful = vec![false; facts.len()];
    if !reports.iter().any(ModuleReport::has_errors) {
        return is_doubtful;
    }
    let callers = sources_of(&called_declarations(facts));
    for (node, declaration) in facts.iter().enumerate() {
        let report = &reports[declaration.module.0];
        if report.has_errors_in(declaration.position)
            || declares_an_unknown_error(types, declaration)
            || rests_on_something_unknown(types, declaration)
        {
            visit_from(node, &callers, &mut is_doubtful);
        }
    }
    is_doubtful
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
    !declaration.body.has_a_variable_without_a_type
        && (calls_something_unknown(declaration)
            || fails_with_something_unknown(types, declaration))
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
