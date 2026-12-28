use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionSet {
    pub conditions: Vec<ExpressionId>,
    pub body: Span,
}
