use crate::span::Span;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::name_set::NameSet;
use crate::syntax::specification_key::SpecificationKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Specification {
    pub needs: Option<NameSet>,
    pub fails: Option<NameSet>,
    pub requires: Option<ConditionSet>,
    pub ensures: Option<ConditionSet>,
    pub body: Span,
    pub span: Span,
}

impl Specification {
    pub fn set_of(&self, key: SpecificationKey) -> Option<Span> {
        match key {
            SpecificationKey::Needs => self.needs.as_ref().map(|set| set.body),
            SpecificationKey::Fails => self.fails.as_ref().map(|set| set.body),
            SpecificationKey::Requires => self.requires.as_ref().map(|set| set.body),
            SpecificationKey::Ensures => self.ensures.as_ref().map(|set| set.body),
        }
    }

    pub fn effect_names(&self) -> &[Span] {
        match &self.needs {
            Some(effects) => &effects.names,
            None => &[],
        }
    }

    pub fn error_names(&self) -> &[Span] {
        match &self.fails {
            Some(errors) => &errors.names,
            None => &[],
        }
    }
}
