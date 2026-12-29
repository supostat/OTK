use std::collections::BTreeMap;

use crate::built_in_type::BuiltInType;
use crate::names::type_name::TypeName;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::type_form::TypeForm;

pub struct TypeArena {
    types: Vec<CheckedType>,
    ids: BTreeMap<CheckedType, CheckedTypeId>,
}

impl TypeArena {
    pub const UNKNOWN: CheckedTypeId = CheckedTypeId(0);

    pub fn with_unknown_type() -> TypeArena {
        let mut arena = TypeArena {
            types: Vec::new(),
            ids: BTreeMap::new(),
        };
        arena.add(CheckedType::Unknown);
        arena
    }

    pub fn add(&mut self, checked_type: CheckedType) -> CheckedTypeId {
        if let Some(id) = self.ids.get(&checked_type) {
            return *id;
        }
        let id = CheckedTypeId(self.types.len());
        self.types.push(checked_type);
        self.ids.insert(checked_type, id);
        id
    }

    pub fn checked_type(&self, id: CheckedTypeId) -> CheckedType {
        self.types[id.0]
    }

    pub fn add_named(&mut self, name: TypeName, arguments: &[CheckedTypeId]) -> CheckedTypeId {
        if arguments.len() != name.parameter_names().len() {
            return TypeArena::UNKNOWN;
        }
        let checked_type = match name {
            TypeName::Unknown => CheckedType::Unknown,
            TypeName::Standard(standard) => CheckedType::Standard(standard),
            TypeName::Declared(id) => CheckedType::Declared(id),
            TypeName::BuiltIn(built_in_type) => match built_in_type {
                BuiltInType::Integer(integer) => CheckedType::Integer(integer),
                BuiltInType::Float => CheckedType::Float,
                BuiltInType::Boolean => CheckedType::Boolean,
                BuiltInType::Text => CheckedType::Text,
                BuiltInType::Vector => CheckedType::Vector(arguments[0]),
                BuiltInType::Pool => CheckedType::Pool(arguments[0]),
                BuiltInType::Identifier => CheckedType::Identifier(arguments[0]),
                BuiltInType::Option => CheckedType::Option(arguments[0]),
                BuiltInType::Map => CheckedType::Map {
                    key: arguments[0],
                    value: arguments[1],
                },
            },
        };
        self.add(checked_type)
    }

    pub fn add_form(
        &mut self,
        form: TypeForm,
        receiver: CheckedTypeId,
        arguments: &[CheckedTypeId],
    ) -> CheckedTypeId {
        let checked_type = match form {
            TypeForm::Receiver => return receiver,
            TypeForm::Argument(index) => return arguments[index],
            TypeForm::Integer(integer) => CheckedType::Integer(integer),
            TypeForm::Boolean => CheckedType::Boolean,
            TypeForm::Text => CheckedType::Text,
            TypeForm::Standard(standard) => CheckedType::Standard(standard),
            TypeForm::Vector(element) => {
                CheckedType::Vector(self.add_form(*element, receiver, arguments))
            }
            TypeForm::Identifier(element) => {
                CheckedType::Identifier(self.add_form(*element, receiver, arguments))
            }
            TypeForm::Option(element) => {
                CheckedType::Option(self.add_form(*element, receiver, arguments))
            }
        };
        self.add(checked_type)
    }
}
