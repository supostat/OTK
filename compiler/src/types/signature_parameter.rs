use crate::names::name_check::DISCARD;
use crate::types::checked_type_id::CheckedTypeId;

const FEWEST_PARAMETERS_WITH_NAMES: usize = 3;

pub struct SignatureParameter {
    pub name_of_argument: Option<String>,
    pub declared_type: CheckedTypeId,
}

impl SignatureParameter {
    pub fn of_function(names: Vec<&str>, types: Vec<CheckedTypeId>) -> Vec<SignatureParameter> {
        let has_named_arguments = names.len() >= FEWEST_PARAMETERS_WITH_NAMES;
        let mut parameters = SignatureParameter::without_names(types);
        for (index, name) in names.into_iter().enumerate() {
            if has_named_arguments && index > 0 && name != DISCARD {
                parameters[index].name_of_argument = Some(String::from(name));
            }
        }
        parameters
    }

    pub fn without_names(types: Vec<CheckedTypeId>) -> Vec<SignatureParameter> {
        let mut parameters = Vec::new();
        for declared_type in types {
            parameters.push(SignatureParameter {
                name_of_argument: None,
                declared_type,
            });
        }
        parameters
    }
}
