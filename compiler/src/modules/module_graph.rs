use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::modules::import_path::ImportPath;
use crate::modules::import_target::ImportTarget;
use crate::modules::module::Module;
use crate::modules::module_id::ModuleId;

pub struct ModuleGraph {
    pub root: PathBuf,
    pub modules: Vec<Module>,
    ids: BTreeMap<PathBuf, ModuleId>,
}

impl ModuleGraph {
    pub fn new(root: PathBuf, modules: Vec<Module>) -> ModuleGraph {
        let mut ids = BTreeMap::new();
        for (index, module) in modules.iter().enumerate() {
            ids.insert(module.path_below_root.clone(), ModuleId(index));
        }
        ModuleGraph { root, modules, ids }
    }

    pub fn module(&self, id: ModuleId) -> &Module {
        &self.modules[id.0]
    }

    pub fn target_of(&self, path: &ImportPath) -> ImportTarget {
        if path.is_of_standard_library() {
            return ImportTarget::StandardLibrary;
        }
        for name in path.possible_modules() {
            let Some(id) = self.ids.get(&name.path_below_root()) else {
                continue;
            };
            if name.segments.len() == path.segments.len() {
                return ImportTarget::Module(*id);
            }
            if path.ends_like_a_type() || self.may_declare(*id, path.last()) {
                return ImportTarget::NameIn(*id);
            }
        }
        ImportTarget::Missing
    }

    fn may_declare(&self, id: ModuleId, name: &str) -> bool {
        match &self.module(id).parsed {
            Ok(parsed) => parsed.declaration_named(name).is_some(),
            Err(_) => true,
        }
    }

    pub fn imported_modules(&self, id: ModuleId) -> Vec<ModuleId> {
        let mut imported = Vec::new();
        if let Ok(parsed) = &self.module(id).parsed {
            for import in &parsed.tree.imports {
                let path = ImportPath::of(&parsed.source, import);
                imported.extend(self.target_of(&path).module());
            }
        }
        imported
    }
}
