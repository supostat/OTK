use crate::types::checked_type::CheckedType;
use crate::types::type_answer::TypeAnswer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeQuestion {
    IsCopyable,
    HasClone,
    HasEquality,
    IsMapKey,
    HasFiniteSize,
}

impl TypeQuestion {
    pub const ABOUT_DECLARED_TYPES: [TypeQuestion; 4] = [
        TypeQuestion::IsCopyable,
        TypeQuestion::HasClone,
        TypeQuestion::HasEquality,
        TypeQuestion::IsMapKey,
    ];

    pub fn answer(self, checked_type: CheckedType) -> TypeAnswer {
        match checked_type {
            CheckedType::Unknown
            | CheckedType::Nothing
            | CheckedType::Never
            | CheckedType::Undecided => TypeAnswer::Yes,
            CheckedType::Declared(_) | CheckedType::Standard(_) => TypeAnswer::AsItsParts,
            CheckedType::Integer(_) => TypeAnswer::Yes,
            _ => match self {
                TypeQuestion::IsCopyable => is_copyable(checked_type),
                TypeQuestion::HasClone => has_clone(checked_type),
                TypeQuestion::HasEquality => has_equality(checked_type),
                TypeQuestion::IsMapKey => is_map_key(checked_type),
                TypeQuestion::HasFiniteSize => has_finite_size(checked_type),
            },
        }
    }
}

fn is_copyable(checked_type: CheckedType) -> TypeAnswer {
    match checked_type {
        CheckedType::Float | CheckedType::Boolean | CheckedType::Identifier(_) => TypeAnswer::Yes,
        _ => TypeAnswer::No,
    }
}

fn has_clone(checked_type: CheckedType) -> TypeAnswer {
    match checked_type {
        CheckedType::Map { .. } | CheckedType::Pool(_) | CheckedType::Outcome { .. } => {
            TypeAnswer::No
        }
        CheckedType::Vector(_) | CheckedType::Option(_) => TypeAnswer::AsItsParts,
        _ => TypeAnswer::Yes,
    }
}

fn has_equality(checked_type: CheckedType) -> TypeAnswer {
    match checked_type {
        CheckedType::Pool(_) | CheckedType::Outcome { .. } => TypeAnswer::No,
        CheckedType::Vector(_) | CheckedType::Option(_) | CheckedType::Map { .. } => {
            TypeAnswer::AsItsParts
        }
        _ => TypeAnswer::Yes,
    }
}

fn is_map_key(checked_type: CheckedType) -> TypeAnswer {
    match checked_type {
        CheckedType::Text | CheckedType::Boolean | CheckedType::Identifier(_) => TypeAnswer::Yes,
        _ => TypeAnswer::No,
    }
}

fn has_finite_size(checked_type: CheckedType) -> TypeAnswer {
    match checked_type {
        CheckedType::Option(_) => TypeAnswer::AsItsParts,
        CheckedType::Map { .. } => TypeAnswer::AsItsKey,
        _ => TypeAnswer::Yes,
    }
}
