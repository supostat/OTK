#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpecificationKey {
    Needs,
    Fails,
    Requires,
    Ensures,
}

impl SpecificationKey {
    pub const ALL: [SpecificationKey; 4] = [
        SpecificationKey::Needs,
        SpecificationKey::Fails,
        SpecificationKey::Requires,
        SpecificationKey::Ensures,
    ];

    pub fn word(self) -> &'static str {
        match self {
            SpecificationKey::Needs => "needs",
            SpecificationKey::Fails => "fails",
            SpecificationKey::Requires => "requires",
            SpecificationKey::Ensures => "ensures",
        }
    }

    pub fn of_word(word: &str) -> Option<SpecificationKey> {
        SpecificationKey::ALL
            .into_iter()
            .find(|key| key.word() == word)
    }
}
