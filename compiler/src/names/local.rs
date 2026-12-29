use crate::names::local_kind::LocalKind;

pub struct Local {
    pub name: String,
    pub offset: usize,
    pub kind: LocalKind,
    pub is_assigned: bool,
    pub is_used: bool,
}
