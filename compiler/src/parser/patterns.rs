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
use crate::text_segment::TextSegment;
use crate::token_kind::TokenKind;

const FLOAT_LITERAL: &str = "a float literal";
const INTERPOLATED_STRING: &str = "a string with an interpolation";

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
            self.parse_integer_after_minus(source, start)?
        } else if let Some(literal) = self.parse_literal() {
            reject_literal_that_is_no_pattern(&literal, start)?;
            PatternKind::Literal(literal)
        } else {
            self.parse_variant_pattern(source, expected)?
        };
        Ok(Pattern {
            kind,
            span: self.span_from(start),
        })
    }

    fn parse_integer_after_minus(
        &mut self,
        source: &SourceFile,
        minus: usize,
    ) -> Result<PatternKind, SyntaxError> {
        if self.kind() == TokenKind::Float {
            return Err(invalid_pattern_literal(FLOAT_LITERAL, minus));
        }
        let integer = self
            .expect(source, TokenKind::Int, "an integer after `-`")?
            .span;
        Ok(PatternKind::NegativeInteger { integer })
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

fn reject_literal_that_is_no_pattern(literal: &Literal, offset: usize) -> Result<(), SyntaxError> {
    match literal {
        Literal::Float => Err(invalid_pattern_literal(FLOAT_LITERAL, offset)),
        Literal::Text(segments) if has_interpolation(segments) => {
            Err(invalid_pattern_literal(INTERPOLATED_STRING, offset))
        }
        _ => Ok(()),
    }
}

fn has_interpolation(segments: &[TextSegment]) -> bool {
    segments
        .iter()
        .any(|segment| matches!(segment, TextSegment::Path(_)))
}

fn invalid_pattern_literal(literal: &str, offset: usize) -> SyntaxError {
    SyntaxError {
        code: DiagnosticCode::InvalidPatternLiteral,
        offset,
        message: format!("{literal} is not a pattern; compare the value in an `if`"),
        fix: None,
    }
}
