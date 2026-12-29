use std::collections::BTreeMap;

use crate::names::declaration_id::DeclarationId;
use crate::shortest_cycles::shortest_cycles;
use crate::types::declared_types::DeclaredTypes;
use crate::types::type_question::TypeQuestion;

pub fn cycles_of_types(types: &DeclaredTypes) -> BTreeMap<DeclarationId, Vec<DeclarationId>> {
    let declarations = types.declarations_of_types();
    let mut positions = BTreeMap::new();
    for (position, declaration) in declarations.iter().enumerate() {
        positions.insert(*declaration, position);
    }
    let mut held = Vec::new();
    for declaration in &declarations {
        let parts = types.declaration(*declaration).parts();
        let mut targets = Vec::new();
        for target in types.ask(TypeQuestion::HasFiniteSize, parts).declared {
            targets.push(positions[&target]);
        }
        held.push(targets);
    }
    let mut cycles = BTreeMap::new();
    for (first, path) in shortest_cycles(held) {
        let mut cycle = Vec::new();
        for position in path {
            cycle.push(declarations[position]);
        }
        cycles.insert(declarations[first], cycle);
    }
    cycles
}
