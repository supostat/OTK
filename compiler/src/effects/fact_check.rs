use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::doubtful_declarations::doubtful_declarations;
use crate::effects::mark_check::{needless_marks, wrong_marks};
use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_report::ModuleReport;
use crate::names::program_names::ProgramNames;
use crate::types::program_types::ProgramTypes;

pub fn check_facts(
    graph: &ModuleGraph,
    names: &ProgramNames,
    types: &ProgramTypes,
    facts: &[DeclarationFacts],
    reports: &mut [ModuleReport],
) {
    for declaration in facts {
        if let Ok(parsed) = &graph.module(declaration.module).parsed {
            let errors = wrong_marks(names, types, parsed, &declaration.body);
            reports[declaration.module.0].add_errors_in(declaration.position, errors);
        }
    }
    let is_doubtful = doubtful_declarations(facts, reports);
    for (node, declaration) in facts.iter().enumerate() {
        if !is_doubtful[node]
            && let Ok(parsed) = &graph.module(declaration.module).parsed
        {
            let errors = needless_marks(types, parsed, &declaration.body);
            reports[declaration.module.0].add_errors_in(declaration.position, errors);
        }
    }
}
