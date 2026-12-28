use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInitializer {
    pub name: Span,
    pub value: ExpressionId,
    pub span: Span,
}
