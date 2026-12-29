use crate::connected_groups::{sources_of, visit_from};
use crate::effects::call_graph::called_declarations;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::modules::module_report::ModuleReport;
use crate::types::callee::Callee;
use crate::types::program_types::ProgramTypes;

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
            || calls_something_unknown(declaration)
            || fails_with_something_unknown(types, declaration)
        {
            visit_from(node, &callers, &mut is_doubtful);
        }
    }
    is_doubtful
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
