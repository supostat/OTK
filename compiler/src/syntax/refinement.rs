use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refinement {
    pub name: Span,
    pub base: TypeId,
    pub predicate: ExpressionId,
}
