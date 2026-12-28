use super::{Parser, starts_with_uppercase};
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::binding::Binding;
use crate::syntax::literal::Literal;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::pattern::Pattern;
use crate::syntax::pattern_kind::PatternKind;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn parse_match_arm(&mut self, source: &SourceFile) -> Result<MatchArm, SyntaxError> {
        let start = self.start();
        let mut alternatives = vec![self.parse_pattern(source, "a pattern or `}`")?];
        while self.consume(TokenKind::Pipe) {
            alternatives.push(self.parse_pattern(source, "a pattern")?);
        }
        self.expect(source, TokenKind::FatArrow, "`=>`")?;
        let body = if self.kind() == TokenKind::LBrace {
            ArmBody::Block(self.parse_block(source)?)
        } else {
            ArmBody::Expression(self.parse_expression(source)?)
        };
        Ok(MatchArm {
            alternatives,
            body,
            span: self.span_from(start),
        })
    }

    fn parse_pattern(
        &mut self,
        source: &SourceFile,
        expected: &str,
    ) -> Result<Pattern, SyntaxError> {
        let start = self.start();
        let kind = if self.consume(TokenKind::Underscore) {
            PatternKind::Anything
        } else if self.consume(TokenKind::Minus) {
            self.parse_literal_after_minus(source)?
        } else if let Some(literal) = self.parse_literal() {
            PatternKind::Literal(literal)
        } else {
            self.parse_variant_pattern(source, expected)?
        };
        Ok(Pattern {
            kind,
            span: self.span_from(start),
        })
    }

    fn parse_literal_after_minus(
        &mut self,
        source: &SourceFile,
    ) -> Result<PatternKind, SyntaxError> {
        let literal = match self.kind() {
            TokenKind::Int => Literal::Integer,
            TokenKind::Float => Literal::Float,
            _ => return Err(self.unexpected(source, "a number after `-`")),
        };
        Ok(PatternKind::NegativeLiteral {
            literal,
            literal_span: self.advance().span,
        })
    }

    fn parse_variant_pattern(
        &mut self,
        source: &SourceFile,
        expected: &str,
    ) -> Result<PatternKind, SyntaxError> {
        let mut path = vec![self.expect(source, TokenKind::Ident, expected)?.span];
        while self.consume(TokenKind::Dot) {
            path.push(
                self.expect(source, TokenKind::Ident, "a variant name")?
                    .span,
            );
        }
        let mut bindings = Vec::new();
        if self.consume(TokenKind::LParen) {
            loop {
                bindings.push(self.parse_binding(source)?);
                self.separate(source, TokenKind::RParen, "`,` or `)`")?;
                if self.consume(TokenKind::RParen) {
                    break;
                }
            }
        }
        Ok(PatternKind::Variant { path, bindings })
    }

    fn parse_binding(&mut self, source: &SourceFile) -> Result<Binding, SyntaxError> {
        if self.is_at_nested_pattern(source) {
            return Err(SyntaxError {
                code: DiagnosticCode::NestedPattern,
                offset: self.start(),
                message: String::from(
                    "patterns do not nest: a payload position holds a lowercase name or `_`",
                ),
                fix: None,
            });
        }
        let name = match self.kind() {
            TokenKind::Ident | TokenKind::Underscore => self.advance().span,
            _ => return Err(self.unexpected(source, "a name or `_`")),
        };
        let declared_type = if self.consume(TokenKind::Colon) {
            Some(self.parse_type(source)?)
        } else {
            None
        };
        Ok(Binding {
            name,
            declared_type,
            span: self.span_from(name.start),
        })
    }

    fn is_at_nested_pattern(&self, source: &SourceFile) -> bool {
        let continues_as_pattern = matches!(
            self.following_kind(1),
            Some(TokenKind::Dot | TokenKind::LParen | TokenKind::Pipe)
        );
        match self.kind() {
            TokenKind::Ident => {
                continues_as_pattern || starts_with_uppercase(source, self.current())
            }
            TokenKind::Underscore => continues_as_pattern,
            TokenKind::Minus => matches!(
                self.following_kind(1),
                Some(TokenKind::Int | TokenKind::Float)
            ),
            TokenKind::Int
            | TokenKind::Float
            | TokenKind::Byte
            | TokenKind::Text
            | TokenKind::KwTrue
            | TokenKind::KwFalse => true,
            _ => false,
        }
    }
}
