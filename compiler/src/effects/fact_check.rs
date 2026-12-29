use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::doubtful_declarations::doubtful_declarations;
use crate::effects::mark_check::{needless_marks, wrong_marks};
use crate::effects::propagation_group::PropagationGroup;
use crate::effects::undeclared_errors::undeclared_errors;
use crate::effects::unused_errors::unused_errors;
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
            let mut errors = wrong_marks(names, types, parsed, &declaration.body);
            errors.extend(undeclared_errors(names, types, parsed, declaration));
            reports[declaration.module.0].add_errors_in(declaration.position, errors);
        }
    }
    let is_doubtful = doubtful_declarations(types, facts, reports);
    for (node, declaration) in facts.iter().enumerate() {
        if !is_doubtful[node]
            && let Ok(parsed) = &graph.module(declaration.module).parsed
        {
            let errors = needless_marks(types, parsed, &declaration.body);
            reports[declaration.module.0].add_errors_in(declaration.position, errors);
        }
    }
    let is_doubtful = doubtful_declarations(types, facts, reports);
    for group in PropagationGroup::all_in(facts) {
        for node in &group.members {
            let declaration = &facts[*node];
            if !is_doubtful[*node]
                && let Ok(parsed) = &graph.module(declaration.module).parsed
            {
                let errors = unused_errors(names, types, parsed, declaration, &group);
                reports[declaration.module.0].add_errors_in(declaration.position, errors);
            }
        }
    }
}
