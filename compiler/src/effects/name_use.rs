use crate::types::callee::Callee;

pub struct NameUse<Name> {
    pub name: Name,
    pub callee: Option<Callee>,
}
