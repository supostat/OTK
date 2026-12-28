use crate::span::Span;
use crate::syntax::field::Field;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub name: Span,
    pub fields: Vec<Field>,
    pub body: Span,
}
