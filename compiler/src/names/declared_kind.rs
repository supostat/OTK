use std::collections::BTreeSet;

pub enum DeclaredKind {
    Constant,
    Function,
    Method,
    Structure { fields: BTreeSet<String> },
    Enumeration { variants: BTreeSet<String> },
    Refinement,
}

impl DeclaredKind {
    pub fn is_type(&self) -> bool {
        matches!(
            self,
            DeclaredKind::Structure { .. }
                | DeclaredKind::Enumeration { .. }
                | DeclaredKind::Refinement
        )
    }
}
