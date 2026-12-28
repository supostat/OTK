use crate::span::Span;
use crate::syntax::statement_kind::StatementKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}
