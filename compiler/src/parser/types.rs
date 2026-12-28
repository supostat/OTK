use super::Parser;
use crate::source_file::SourceFile;
use crate::syntax::type_id::TypeId;
use crate::syntax::type_reference::TypeReference;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn parse_type(&mut self, source: &SourceFile) -> Result<TypeId, SyntaxError> {
        self.enter("a type")?;
        let start = self.start();
        let mut path = vec![self.expect(source, TokenKind::Ident, "a type")?.span];
        if self.consume(TokenKind::Dot) {
            path.push(self.expect(source, TokenKind::Ident, "a type name")?.span);
        }
        let mut arguments = Vec::new();
        if self.consume(TokenKind::Less) {
            loop {
                arguments.push(self.parse_type(source)?);
                self.separate(source, TokenKind::Greater, "`,` or `>`")?;
                if self.consume(TokenKind::Greater) {
                    break;
                }
            }
        }
        self.leave();
        let span = self.span_from(start);
        Ok(self.tree.add_type(TypeReference {
            path,
            arguments,
            span,
        }))
    }
}
