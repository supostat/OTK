use std::collections::BTreeMap;

use crate::built_in_type::BuiltInType;
use crate::names::type_name::TypeName;
use crate::types::checked_type::CheckedType;
use crate::types::checked_type_id::CheckedTypeId;
use crate::types::error_set_id::ErrorSetId;
use crate::types::type_form::TypeForm;

pub struct TypeArena {
    types: Vec<CheckedType>,
    ids: BTreeMap<CheckedType, CheckedTypeId>,
    error_sets: Vec<Vec<CheckedTypeId>>,
    ids_of_error_sets: BTreeMap<Vec<CheckedTypeId>, ErrorSetId>,
}

impl TypeArena {
    pub const UNKNOWN: CheckedTypeId = CheckedTypeId(0);
    pub const NOTHING: CheckedTypeId = CheckedTypeId(1);
    pub const NEVER: CheckedTypeId = CheckedTypeId(2);
    pub const UNDECIDED: CheckedTypeId = CheckedTypeId(3);

    pub fn with_types_of_no_value() -> TypeArena {
        let mut arena = TypeArena {
            types: Vec::new(),
            ids: BTreeMap::new(),
            error_sets: Vec::new(),
            ids_of_error_sets: BTreeMap::new(),
        };
        arena.add(CheckedType::Unknown);
        arena.add(CheckedType::Nothing);
        arena.add(CheckedType::Never);
        arena.add(CheckedType::Undecided);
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

    pub fn add_outcome(
        &mut self,
        success: CheckedTypeId,
        mut errors: Vec<CheckedTypeId>,
    ) -> CheckedTypeId {
        errors.sort();
        errors.dedup();
        let known_set = self.ids_of_error_sets.get(&errors).copied();
        let errors = match known_set {
            Some(id) => id,
            None => {
                let id = ErrorSetId(self.error_sets.len());
                self.error_sets.push(errors.clone());
                self.ids_of_error_sets.insert(errors, id);
                id
            }
        };
        self.add(CheckedType::Outcome { success, errors })
    }

    pub fn is_outcome(
        &self,
        id: CheckedTypeId,
        success: CheckedTypeId,
        errors: &[CheckedTypeId],
    ) -> bool {
        let CheckedType::Outcome {
            success: known_success,
            errors: known_errors,
        } = self.checked_type(id)
        else {
            return false;
        };
        let known_errors = self.error_set(known_errors);
        success == known_success
            && errors.iter().all(|error| known_errors.contains(error))
            && known_errors.iter().all(|error| errors.contains(error))
    }

    pub fn error_set(&self, id: ErrorSetId) -> &[CheckedTypeId] {
        &self.error_sets[id.0]
    }

    pub fn is_result_of_a_needless_try(&self, id: CheckedTypeId) -> bool {
        match self.checked_type(id) {
            CheckedType::Outcome { errors, .. } => self.error_set(errors).is_empty(),
            _ => false,
        }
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
