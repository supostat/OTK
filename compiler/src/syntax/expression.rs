use crate::span::Span;
use crate::syntax::expression_kind::ExpressionKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}
