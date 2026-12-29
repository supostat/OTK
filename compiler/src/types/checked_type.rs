use crate::integer_type::IntegerType;
use crate::modules::standard_type::StandardType;
use crate::names::declaration_id::DeclarationId;
use crate::types::checked_type_id::CheckedTypeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckedType {
    Unknown,
    Integer(IntegerType),
    Float,
    Boolean,
    Text,
    Vector(CheckedTypeId),
    Map {
        key: CheckedTypeId,
        value: CheckedTypeId,
    },
    Pool(CheckedTypeId),
    Identifier(CheckedTypeId),
    Option(CheckedTypeId),
    Standard(&'static StandardType),
    Declared(DeclarationId),
}

impl CheckedType {
    pub fn arguments(self) -> Vec<CheckedTypeId> {
        match self {
            CheckedType::Vector(argument)
            | CheckedType::Pool(argument)
            | CheckedType::Identifier(argument)
            | CheckedType::Option(argument) => vec![argument],
            CheckedType::Map { key, value } => vec![key, value],
            CheckedType::Unknown
            | CheckedType::Integer(_)
            | CheckedType::Float
            | CheckedType::Boolean
            | CheckedType::Text
            | CheckedType::Standard(_)
            | CheckedType::Declared(_) => Vec::new(),
        }
    }

    pub fn is_refinement_base(self) -> bool {
        matches!(
            self,
            CheckedType::Integer(_) | CheckedType::Text | CheckedType::Unknown
        )
    }

    pub fn is_ordered(self) -> bool {
        matches!(
            self,
            CheckedType::Integer(_) | CheckedType::Float | CheckedType::Text | CheckedType::Unknown
        )
    }
}
