use std::collections::BTreeMap;

use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;
use crate::names::declaration_cycles::cycles_of_declarations;
use crate::names::declaration_id::DeclarationId;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::expression_id::ExpressionId;
use crate::types::constant_value::constants_in_value;

pub fn cycles_of_constants(
    graph: &ModuleGraph,
    names: &ProgramNames,
) -> BTreeMap<DeclarationId, Vec<DeclarationId>> {
    let mut constants = Vec::new();
    let mut needed = Vec::new();
    for (position, module) in graph.modules.iter().enumerate() {
        let Ok(parsed) = &module.parsed else {
            continue;
        };
        let module = ModuleId(position);
        let mut next_named = 0;
        for declaration in &parsed.tree.declarations {
            if let DeclarationKind::Constant(constant) = &declaration.kind {
                constants.push(DeclarationId {
                    module,
                    index: next_named,
                });
                needed.push(needed_constants(names, module, parsed, constant.value));
            }
            if declaration.kind.name().is_some() {
                next_named += 1;
            }
        }
    }
    cycles_of_declarations(&constants, &needed)
}

fn needed_constants(
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    value: ExpressionId,
) -> Vec<DeclarationId> {
    let mut needed = Vec::new();
    if let Ok(references) = constants_in_value(names, module, parsed, value) {
        for reference in references {
            needed.push(reference.constant);
        }
    }
    needed
}
