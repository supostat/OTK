use crate::built_in_type::BuiltInType;
use crate::modules::standard_type::StandardType;
use crate::names::declaration_id::DeclarationId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeName {
    BuiltIn(BuiltInType),
    Standard(&'static StandardType),
    Declared(DeclarationId),
    Unknown,
}

impl TypeName {
    pub fn parameter_names(self) -> &'static [&'static str] {
        match self {
            TypeName::BuiltIn(built_in_type) => built_in_type.parameter_names(),
            TypeName::Standard(_) | TypeName::Declared(_) | TypeName::Unknown => &[],
        }
    }
}
