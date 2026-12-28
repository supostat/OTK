use crate::span::Span;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub name: Span,
    pub declared_type: Option<TypeId>,
    pub span: Span,
}
