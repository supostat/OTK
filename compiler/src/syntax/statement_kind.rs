use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::iterated::Iterated;
use crate::syntax::local_variable::LocalVariable;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatementKind {
    Let(LocalVariable),
    Var(LocalVariable),
    Assign {
        place: ExpressionId,
        value: ExpressionId,
    },
    While {
        condition: ExpressionId,
        body: Block,
    },
    For {
        name: Span,
        iterated: Iterated,
        body: Block,
    },
    Assert(ExpressionId),
    Expression(ExpressionId),
}
