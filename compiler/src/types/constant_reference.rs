use crate::names::declaration_id::DeclarationId;

pub struct ConstantReference {
    pub offset: usize,
    pub constant: DeclarationId,
}
