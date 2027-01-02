use crate::built_in_type::BuiltInType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_arena::TypeArena;
use crate::types::type_giver_id::TypeGiverId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    Discarded,
    Value,
    Type(CheckedTypeId),
    TypeOfAValue {
        given: CheckedTypeId,
        giver: TypeGiverId,
    },
}

impl Expected {
    pub const ANYTHING: Expected = Expected::Type(TypeArena::UNKNOWN);

    pub fn given_by(giver: TypeGiverId, given: CheckedTypeId) -> Expected {
        if given == TypeArena::UNKNOWN {
            Expected::ANYTHING
        } else {
            Expected::TypeOfAValue { given, giver }
        }
    }

    pub fn expected_type(self) -> Option<CheckedTypeId> {
        match self {
            Expected::Discarded | Expected::Value => None,
            Expected::Type(expected) => Some(expected),
            Expected::TypeOfAValue { given, .. } => Some(given),
        }
    }

    pub fn giver(self) -> Option<TypeGiverId> {
        match self {
            Expected::TypeOfAValue { giver, .. } => Some(giver),
            _ => None,
        }
    }

    pub fn of_first_argument(self, arena: &TypeArena, container: BuiltInType) -> Expected {
        let Some(expected) = self.expected_type() else {
            return Expected::Value;
        };
        if self == Expected::ANYTHING {
            return self;
        }
        let expected = arena.checked_type(expected);
        if expected.built_in_type() != Some(container) {
            return Expected::Value;
        }
        let first_argument = expected.arguments()[0];
        match self.giver() {
            Some(giver) => Expected::given_by(giver, first_argument),
            None => Expected::Type(first_argument),
        }
    }

    pub fn element_of_an_empty_value(
        self,
        arena: &TypeArena,
        container: BuiltInType,
    ) -> CheckedTypeId {
        if self.expected_type().is_none() {
            return TypeArena::UNKNOWN;
        }
        self.of_first_argument(arena, container)
            .expected_type()
            .unwrap_or(TypeArena::UNDECIDED)
    }

    pub fn without_giver(self) -> Expected {
        match self {
            Expected::TypeOfAValue { given, .. } => Expected::Type(given),
            _ => self,
        }
    }
}
