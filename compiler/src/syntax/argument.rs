use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::passing_mode::PassingMode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub label: Option<Span>,
    pub mode: PassingMode,
    pub value: ExpressionId,
    pub span: Span,
}
