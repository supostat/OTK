use crate::built_in_type::BuiltInType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    Discarded,
    Value,
    Type(CheckedTypeId),
}

impl Expected {
    pub const ANYTHING: Expected = Expected::Type(TypeArena::UNKNOWN);

    pub fn of_first_argument(self, arena: &TypeArena, container: BuiltInType) -> Expected {
        let Expected::Type(expected) = self else {
            return Expected::Value;
        };
        if self == Expected::ANYTHING {
            return self;
        }
        let expected = arena.checked_type(expected);
        if expected.built_in_type() == Some(container) {
            Expected::Type(expected.arguments()[0])
        } else {
            Expected::Value
        }
    }

    pub fn beside(self, arena: &TypeArena, found: CheckedTypeId) -> Expected {
        match self {
            Expected::Value if arena.is_result_of_a_needless_try(found) => Expected::ANYTHING,
            Expected::Value => Expected::Type(value_type(found)),
            Expected::Discarded | Expected::Type(_) => self,
        }
    }
}

pub fn value_type(found: CheckedTypeId) -> CheckedTypeId {
    if found == TypeArena::NEVER {
        TypeArena::UNKNOWN
    } else {
        found
    }
}
