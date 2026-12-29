use std::collections::{BTreeMap, VecDeque};

use crate::modules::module_graph::ModuleGraph;
use crate::modules::module_id::ModuleId;

struct RemainingModules {
    imported: Vec<Vec<ModuleId>>,
    importers: Vec<Vec<ModuleId>>,
    imported_count: Vec<usize>,
    importer_count: Vec<usize>,
    is_removed: Vec<bool>,
}

impl RemainingModules {
    fn of(graph: &ModuleGraph) -> RemainingModules {
        let mut imported = Vec::new();
        let mut importers = vec![Vec::new(); graph.modules.len()];
        for index in 0..graph.modules.len() {
            let modules = graph.imported_modules(ModuleId(index));
            for module in &modules {
                importers[module.0].push(ModuleId(index));
            }
            imported.push(modules);
        }
        RemainingModules {
            imported_count: lengths(&imported),
            importer_count: lengths(&importers),
            is_removed: vec![false; graph.modules.len()],
            imported,
            importers,
        }
    }

    fn remove_those_in_no_cycle(&mut self) {
        for index in 0..self.is_removed.len() {
            if self.imported_count[index] == 0 || self.importer_count[index] == 0 {
                self.remove(ModuleId(index));
            }
        }
    }

    fn remove(&mut self, module: ModuleId) {
        let mut waiting = vec![module];
        while let Some(next) = waiting.pop() {
            if self.is_removed[next.0] {
                continue;
            }
            self.is_removed[next.0] = true;
            for importer in &self.importers[next.0] {
                self.imported_count[importer.0] -= 1;
                if self.imported_count[importer.0] == 0 {
                    waiting.push(*importer);
                }
            }
            for imported in &self.imported[next.0] {
                self.importer_count[imported.0] -= 1;
                if self.importer_count[imported.0] == 0 {
                    waiting.push(*imported);
                }
            }
        }
    }

    fn shortest_cycle_from(&self, first: ModuleId) -> Option<Vec<ModuleId>> {
        let mut importer_on_path = BTreeMap::new();
        let mut waiting = VecDeque::from([first]);
        while let Some(module) = waiting.pop_front() {
            for imported in &self.imported[module.0] {
                if *imported == first {
                    return Some(path_to(module, first, &importer_on_path));
                }
                if !self.is_removed[imported.0] && !importer_on_path.contains_key(imported) {
                    importer_on_path.insert(*imported, module);
                    waiting.push_back(*imported);
                }
            }
        }
        None
    }
}

fn lengths(lists: &[Vec<ModuleId>]) -> Vec<usize> {
    let mut lengths = Vec::new();
    for list in lists {
        lengths.push(list.len());
    }
    lengths
}

fn path_to(
    last: ModuleId,
    first: ModuleId,
    importer_on_path: &BTreeMap<ModuleId, ModuleId>,
) -> Vec<ModuleId> {
    let mut path = vec![last];
    let mut module = last;
    while module != first {
        module = importer_on_path[&module];
        path.push(module);
    }
    path.reverse();
    path
}

pub fn import_cycles(graph: &ModuleGraph) -> BTreeMap<ModuleId, Vec<ModuleId>> {
    let mut remaining = RemainingModules::of(graph);
    remaining.remove_those_in_no_cycle();
    let mut cycles = BTreeMap::new();
    for index in 0..graph.modules.len() {
        let first = ModuleId(index);
        if remaining.is_removed[index] {
            continue;
        }
        if let Some(cycle) = remaining.shortest_cycle_from(first) {
            cycles.insert(first, cycle);
        }
        remaining.remove(first);
    }
    cycles
}
