use std::collections::BTreeMap;

use crate::names::declaration_id::DeclarationId;
use crate::shortest_cycles::shortest_cycles;

pub fn cycles_of_declarations(
    declarations: &[DeclarationId],
    needed: &[Vec<DeclarationId>],
) -> BTreeMap<DeclarationId, Vec<DeclarationId>> {
    let mut positions = BTreeMap::new();
    for (position, declaration) in declarations.iter().enumerate() {
        positions.insert(*declaration, position);
    }
    let mut targets = Vec::new();
    for needed_by_one in needed {
        let mut targets_of_one = Vec::new();
        for declaration in needed_by_one {
            targets_of_one.push(positions[declaration]);
        }
        targets.push(targets_of_one);
    }
    let mut cycles = BTreeMap::new();
    for (first, path) in shortest_cycles(targets) {
        let mut cycle = Vec::new();
        for position in path {
            cycle.push(declarations[position]);
        }
        cycles.insert(declarations[first], cycle);
    }
    cycles
}
