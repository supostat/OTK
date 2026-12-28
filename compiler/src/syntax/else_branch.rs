use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElseBranch {
    Block(Block),
    If(ExpressionId),
}
