use super::Parser;
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::specification::Specification;
use crate::syntax::specification_key::SpecificationKey;
use crate::syntax_error::SyntaxError;
use crate::token::Token;
use crate::token_kind::TokenKind;

const KEY_ORDER: &str = "`needs`, `fails`, `requires`, `ensures`";

impl Parser {
    pub(super) fn parse_specification(
        &mut self,
        source: &SourceFile,
    ) -> Result<Specification, SyntaxError> {
        let start = self.advance().span.start;
        if source.text_of(self.current().span) != "spec" {
            return Err(self.unexpected(source, "`spec` after `@`"));
        }
        self.advance();
        self.expect(source, TokenKind::LParen, "`(`")?;
        let mut needs = Vec::new();
        let mut fails = Vec::new();
        let mut requires = Vec::new();
        let mut ensures = Vec::new();
        let mut last_key = None;
        while !self.consume(TokenKind::RParen) {
            let word = self.expect(source, TokenKind::Ident, "a key of `@spec` or `)`")?;
            let key = specification_key(source, word, last_key)?;
            self.expect(source, TokenKind::Colon, "`:`")?;
            self.expect(source, TokenKind::LBrace, "`{`")?;
            if self.kind() == TokenKind::RBrace {
                return Err(SyntaxError {
                    code: DiagnosticCode::EmptySpec,
                    offset: word.span.start,
                    message: format!(
                        "the set of `{}` is empty; leave the key out",
                        source.text_of(word.span)
                    ),
                });
            }
            match key {
                SpecificationKey::Needs => needs = self.parse_names(source, "an effect name")?,
                SpecificationKey::Fails => fails = self.parse_names(source, "an error type")?,
                SpecificationKey::Requires => requires = self.parse_conditions(source)?,
                SpecificationKey::Ensures => ensures = self.parse_conditions(source)?,
            }
            last_key = Some(key);
            self.separate(source, TokenKind::RParen, "`,` or `)`")?;
        }
        if last_key.is_none() {
            return Err(SyntaxError {
                code: DiagnosticCode::EmptySpec,
                offset: start,
                message: String::from("`@spec` has no keys; leave it out"),
            });
        }
        let span = self.span_from(start);
        self.end_line(source)?;
        Ok(Specification {
            needs,
            fails,
            requires,
            ensures,
            span,
        })
    }

    fn parse_names(
        &mut self,
        source: &SourceFile,
        expected: &str,
    ) -> Result<Vec<Span>, SyntaxError> {
        let mut names = Vec::new();
        while !self.consume(TokenKind::RBrace) {
            names.push(self.expect(source, TokenKind::Ident, expected)?.span);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(names)
    }

    fn parse_conditions(&mut self, source: &SourceFile) -> Result<Vec<ExpressionId>, SyntaxError> {
        let mut conditions = Vec::new();
        while !self.consume(TokenKind::RBrace) {
            conditions.push(self.parse_expression(source)?);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(conditions)
    }
}

fn specification_key(
    source: &SourceFile,
    word: Token,
    last_key: Option<SpecificationKey>,
) -> Result<SpecificationKey, SyntaxError> {
    let text = source.text_of(word.span);
    let Some(key) = SpecificationKey::of_word(text) else {
        return Err(SyntaxError {
            code: DiagnosticCode::UnknownSpecKey,
            offset: word.span.start,
            message: format!("`{text}` is not a key of `@spec`; the keys are {KEY_ORDER}"),
        });
    };
    if last_key.is_some_and(|last| last >= key) {
        return Err(SyntaxError {
            code: DiagnosticCode::MisplacedSpecKey,
            offset: word.span.start,
            message: format!(
                "misplaced key `{text}`: each key stands at most once, in the order {KEY_ORDER}"
            ),
        });
    }
    Ok(key)
}
