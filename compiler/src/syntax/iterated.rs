use crate::syntax::expression_id::ExpressionId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iterated {
    Collection(ExpressionId),
    Range {
        from: ExpressionId,
        to: ExpressionId,
    },
}
