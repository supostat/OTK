#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpecificationKey {
    Needs,
    Fails,
    Requires,
    Ensures,
}

impl SpecificationKey {
    pub fn of_word(word: &str) -> Option<SpecificationKey> {
        match word {
            "needs" => Some(SpecificationKey::Needs),
            "fails" => Some(SpecificationKey::Fails),
            "requires" => Some(SpecificationKey::Requires),
            "ensures" => Some(SpecificationKey::Ensures),
            _ => None,
        }
    }
}
