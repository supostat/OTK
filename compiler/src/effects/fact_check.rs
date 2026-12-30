use crate::diagnostic::Diagnostic;
use crate::effects::declaration_facts::DeclarationFacts;
use crate::effects::declared_effects::DeclaredEffects;
use crate::effects::doubtful_declarations::{doubtful_declarations, functions_among};
use crate::effects::effect_check::wrong_effects;
use crate::effects::mark_check::{needless_marks, wrong_marks};
use crate::effects::undeclared_errors::undeclared_errors;
use crate::effects::unused_effects::{groups_by_effects, unused_effects};
use crate::effects::unused_errors::{groups_by_errors, unused_errors};
use crate::effects::wrong_patterns::wrong_patterns;
use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_report::ModuleReport;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::types::program_types::ProgramTypes;

pub fn check_facts(
    graph: &ModuleGraph,
    names: &ProgramNames,
    types: &ProgramTypes,
    facts: &[DeclarationFacts],
    reports: &mut [ModuleReport],
) {
    let effects = DeclaredEffects::of(graph, facts);
    for declaration in facts {
        add_errors_in(graph, reports, declaration, |parsed| {
            let mut errors = wrong_effects(names, &effects, parsed, declaration);
            errors.extend(wrong_marks(
                names,
                types,
                &effects,
                parsed,
                &declaration.body,
            ));
            errors.extend(undeclared_errors(
                names,
                types,
                &effects,
                parsed,
                declaration,
            ));
            errors
        });
    }
    let is_doubtful = doubtful_declarations(types, facts, reports);
    let doubtful_functions = functions_among(facts, &is_doubtful);
    for declaration in facts {
        let errors = wrong_patterns(types, &declaration.body, &doubtful_functions);
        reports[declaration.module.0].add_errors_in(declaration.position, errors);
    }
    let is_doubtful = doubtful_declarations(types, facts, reports);
    for (node, declaration) in facts.iter().enumerate() {
        if !is_doubtful[node] {
            add_errors_in(graph, reports, declaration, |parsed| {
                needless_marks(types, parsed, &declaration.body)
            });
        }
    }
    let is_doubtful = doubtful_declarations(types, facts, reports);
    for group in groups_by_effects(&effects, facts) {
        for node in &group.members {
            let declaration = &facts[*node];
            if !is_doubtful[*node] {
                add_errors_in(graph, reports, declaration, |parsed| {
                    unused_effects(names, parsed, declaration, &group)
                });
            }
        }
    }
    for group in groups_by_errors(facts) {
        for node in &group.members {
            let declaration = &facts[*node];
            if !is_doubtful[*node] {
                add_errors_in(graph, reports, declaration, |parsed| {
                    unused_errors(names, types, parsed, declaration, &group)
                });
            }
        }
    }
}

fn add_errors_in(
    graph: &ModuleGraph,
    reports: &mut [ModuleReport],
    declaration: &DeclarationFacts,
    errors_in: impl Fn(&ParsedSource) -> Vec<Diagnostic>,
) {
    if let Ok(parsed) = &graph.module(declaration.module).parsed {
        let errors = errors_in(parsed);
        let report = &mut reports[declaration.module.0];
        report.add_errors_with_one_fix_for_a_line(declaration.position, errors);
    }
}
