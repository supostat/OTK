use crate::span::Span;
use crate::syntax::binding::Binding;
use crate::syntax::literal::Literal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternKind {
    Anything,
    Literal(Literal),
    NegativeLiteral {
        literal: Literal,
        literal_span: Span,
    },
    Variant {
        path: Vec<Span>,
        bindings: Vec<Binding>,
    },
}
