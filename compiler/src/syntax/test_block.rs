use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::specification::Specification;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestBlock {
    pub name: Span,
    pub specification: Option<Specification>,
    pub body: Block,
}
