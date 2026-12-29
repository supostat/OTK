use crate::modules::module_id::ModuleId;
use crate::modules::standard_module::StandardModule;

#[derive(Clone, Copy)]
pub enum ImportedModule {
    Program(ModuleId),
    Standard(&'static StandardModule),
}
