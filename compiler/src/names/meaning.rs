use crate::names::imported_module::ImportedModule;
use crate::names::type_name::TypeName;

#[derive(Clone, Copy)]
pub enum Meaning {
    Value,
    Type(TypeName),
    Module(ImportedModule),
    Unknown,
}
