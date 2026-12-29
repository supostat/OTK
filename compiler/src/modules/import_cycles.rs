use std::collections::BTreeMap;

use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;
use crate::shortest_cycles::shortest_cycles;

pub fn import_cycles(graph: &ModuleGraph) -> BTreeMap<ModuleId, Vec<ModuleId>> {
    let mut imported = Vec::new();
    for index in 0..graph.modules.len() {
        let mut targets = Vec::new();
        for module in graph.imported_modules(ModuleId(index)) {
            targets.push(module.0);
        }
        imported.push(targets);
    }
    let mut cycles = BTreeMap::new();
    for (first, path) in shortest_cycles(imported) {
        let mut cycle = Vec::new();
        for index in path {
            cycle.push(ModuleId(index));
        }
        cycles.insert(ModuleId(first), cycle);
    }
    cycles
}
