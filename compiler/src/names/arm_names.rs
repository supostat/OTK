use std::collections::BTreeSet;

pub struct ArmNames {
    pub first_local: usize,
    pub of_alternative: BTreeSet<String>,
    pub rejected: BTreeSet<String>,
}
