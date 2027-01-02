use crate::built_in_type::BuiltInType;
use crate::integer_type::IntegerType;
use crate::modules::standard_type::StandardType;
use crate::names::declaration_id::DeclarationId;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::error_set_id::ErrorSetId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckedType {
    Unknown,
    Nothing,
    Never,
    Undecided,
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
    Outcome {
        success: CheckedTypeId,
        errors: ErrorSetId,
    },
}

impl CheckedType {
    pub fn arguments(self) -> Vec<CheckedTypeId> {
        match self {
            CheckedType::Vector(argument)
            | CheckedType::Pool(argument)
            | CheckedType::Identifier(argument)
            | CheckedType::Option(argument) => vec![argument],
            CheckedType::Map { key, value } => vec![key, value],
            _ => Vec::new(),
        }
    }

    pub fn built_in_type(self) -> Option<BuiltInType> {
        match self {
            CheckedType::Integer(integer) => Some(BuiltInType::Integer(integer)),
            CheckedType::Float => Some(BuiltInType::Float),
            CheckedType::Boolean => Some(BuiltInType::Boolean),
            CheckedType::Text => Some(BuiltInType::Text),
            CheckedType::Vector(_) => Some(BuiltInType::Vector),
            CheckedType::Map { .. } => Some(BuiltInType::Map),
            CheckedType::Pool(_) => Some(BuiltInType::Pool),
            CheckedType::Identifier(_) => Some(BuiltInType::Identifier),
            CheckedType::Option(_) => Some(BuiltInType::Option),
            CheckedType::Unknown
            | CheckedType::Nothing
            | CheckedType::Never
            | CheckedType::Undecided
            | CheckedType::Standard(_)
            | CheckedType::Declared(_)
            | CheckedType::Outcome { .. } => None,
        }
    }

    pub fn is_sortable(self) -> bool {
        self.is_refinement_base()
    }

    pub fn is_refinement_base(self) -> bool {
        matches!(
            self,
            CheckedType::Integer(_) | CheckedType::Text | CheckedType::Unknown
        )
    }

    pub fn is_integer(self) -> bool {
        matches!(self, CheckedType::Integer(_) | CheckedType::Unknown)
    }

    pub fn has_arithmetic(self) -> bool {
        matches!(
            self,
            CheckedType::Integer(_) | CheckedType::Float | CheckedType::Unknown
        )
    }

    pub fn is_ordered(self) -> bool {
        matches!(
            self,
            CheckedType::Integer(_) | CheckedType::Float | CheckedType::Text | CheckedType::Unknown
        )
    }
}
