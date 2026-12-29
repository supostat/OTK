use crate::modules::module_id::ModuleId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclarationId {
    pub module: ModuleId,
    pub index: usize,
}
