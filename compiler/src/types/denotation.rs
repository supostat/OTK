use crate::names::imported_module::ImportedModule;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::generic_function::GenericFunction;
use crate::types::signature::Signature;

pub enum Denotation {
    Unknown,
    Value(CheckedTypeId),
    Type(CheckedTypeId),
    Module(ImportedModule),
    Callable(Signature),
    Generic(GenericFunction),
}
