use crate::names::declared_kind::DeclaredKind;

pub struct DeclaredName {
    pub name: String,
    pub offset: usize,
    pub is_public: bool,
    pub kind: DeclaredKind,
}
