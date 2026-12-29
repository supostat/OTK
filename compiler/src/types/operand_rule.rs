use crate::syntax::binary_operator::BinaryOperator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandRule {
    Arithmetic,
    Equality,
    Order,
    Range,
}

impl OperandRule {
    pub fn of_operator(operator: BinaryOperator) -> OperandRule {
        match operator {
            BinaryOperator::Equal | BinaryOperator::NotEqual => OperandRule::Equality,
            _ if operator.is_comparison() => OperandRule::Order,
            _ => OperandRule::Arithmetic,
        }
    }
}
