use crate::names::meaning::Meaning;
use crate::names::type_name::TypeName;

pub struct ImportBinding {
    pub offset: usize,
    pub is_of_type: bool,
    pub meaning: Meaning,
}

impl ImportBinding {
    pub fn is_unknown(&self) -> bool {
        matches!(
            self.meaning,
            Meaning::Unknown | Meaning::Type(TypeName::Unknown)
        )
    }
}
