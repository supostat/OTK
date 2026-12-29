use crate::modules::standard_type::StandardType;
use crate::names::declaration_id::DeclarationId;

#[derive(Clone, Copy)]
pub enum TypeName {
    BuiltIn,
    Standard(&'static StandardType),
    Declared(DeclarationId),
    Unknown,
}
