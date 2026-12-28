use crate::syntax::constant::Constant;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::function::Function;
use crate::syntax::refinement::Refinement;
use crate::syntax::structure::Structure;
use crate::syntax::test_block::TestBlock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationKind {
    Constant(Constant),
    Structure(Structure),
    Enumeration(Enumeration),
    Refinement(Refinement),
    Function(Function),
    Test(TestBlock),
}
