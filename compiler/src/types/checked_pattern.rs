use crate::span::Span;
use crate::types::bound_name::BoundName;
use crate::types::matched_values::MatchedValues;

pub struct CheckedPattern {
    pub without_bindings: Span,
    pub matched: MatchedValues,
    pub bound_names: Vec<BoundName>,
}

impl CheckedPattern {
    pub fn bound_name(&self, name: &str) -> Option<&BoundName> {
        self.bound_names.iter().find(|bound| bound.name == name)
    }
}
