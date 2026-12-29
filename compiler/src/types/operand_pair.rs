use crate::syntax::expression_id::ExpressionId;
use crate::types::operand_rule::OperandRule;

#[derive(Clone, Copy)]
pub struct OperandPair {
    pub rule: OperandRule,
    pub symbol: &'static str,
    pub left: ExpressionId,
    pub right: ExpressionId,
}
