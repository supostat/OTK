use crate::span::Span;
use crate::syntax::pattern_kind::PatternKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}
