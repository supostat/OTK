use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Specification {
    pub needs: Vec<Span>,
    pub fails: Vec<Span>,
    pub requires: Vec<ExpressionId>,
    pub ensures: Vec<ExpressionId>,
    pub span: Span,
}
