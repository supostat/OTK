use crate::types::checked_type_id::CheckedTypeId;
use crate::types::field_type::FieldType;
use crate::types::function_types::FunctionTypes;
use crate::types::variant_types::VariantTypes;

#[derive(Debug)]
pub enum DeclarationTypes {
    Constant(CheckedTypeId),
    Structure(Vec<FieldType>),
    Enumeration(Vec<VariantTypes>),
    Refinement(CheckedTypeId),
    Function(FunctionTypes),
}

impl DeclarationTypes {
    pub fn parts(&self) -> Vec<CheckedTypeId> {
        let mut parts = Vec::new();
        match self {
            DeclarationTypes::Structure(fields) => {
                for field in fields {
                    parts.push(field.declared_type);
                }
            }
            DeclarationTypes::Enumeration(variants) => {
                for variant in variants {
                    parts.extend_from_slice(&variant.payload);
                }
            }
            DeclarationTypes::Refinement(base) => parts.push(*base),
            DeclarationTypes::Constant(_) | DeclarationTypes::Function(_) => {}
        }
        parts
    }

    pub fn is_type(&self) -> bool {
        matches!(
            self,
            DeclarationTypes::Structure(_)
                | DeclarationTypes::Enumeration(_)
                | DeclarationTypes::Refinement(_)
        )
    }
}
