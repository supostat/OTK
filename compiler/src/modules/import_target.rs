use crate::modules::module_id::ModuleId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportTarget {
    StandardLibrary,
    Module(ModuleId),
    NameIn(ModuleId),
    Missing,
}

impl ImportTarget {
    pub fn module(self) -> Option<ModuleId> {
        match self {
            ImportTarget::Module(module) | ImportTarget::NameIn(module) => Some(module),
            ImportTarget::StandardLibrary | ImportTarget::Missing => None,
        }
    }
}
