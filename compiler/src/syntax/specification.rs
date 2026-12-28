use crate::span::Span;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::name_set::NameSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Specification {
    pub needs: Option<NameSet>,
    pub fails: Option<NameSet>,
    pub requires: Option<ConditionSet>,
    pub ensures: Option<ConditionSet>,
    pub body: Span,
    pub span: Span,
}
