use crate::span::Span;
use crate::syntax::passing_mode::PassingMode;
use crate::syntax::type_id::TypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub mode: PassingMode,
    pub name: Span,
    pub declared_type: TypeId,
    pub span: Span,
}
