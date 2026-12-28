use crate::span::Span;
use crate::syntax::statement_id::StatementId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub statements: Vec<StatementId>,
    pub span: Span,
}
