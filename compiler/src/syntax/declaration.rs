use crate::span::Span;
use crate::syntax::declaration_kind::DeclarationKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub documentation: Vec<Span>,
    pub is_public: bool,
    pub kind: DeclarationKind,
    pub span: Span,
}
