use crate::span::Span;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub documentation: Vec<Span>,
    pub name: Span,
    pub declared_type: TypeId,
    pub span: Span,
}
