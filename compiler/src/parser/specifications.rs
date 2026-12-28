use super::Parser;
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::name_set::NameSet;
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
        let body_start = self.expect(source, TokenKind::LParen, "`(`")?.span.start;
        let mut needs = None;
        let mut fails = None;
        let mut requires = None;
        let mut ensures = None;
        let mut last_key = None;
        while !self.consume(TokenKind::RParen) {
            let word = self.expect(source, TokenKind::Ident, "a key of `@spec` or `)`")?;
            let key = specification_key(source, word, last_key)?;
            self.expect(source, TokenKind::Colon, "`:`")?;
            let set_start = self.expect(source, TokenKind::LBrace, "`{`")?.span.start;
            if self.kind() == TokenKind::RBrace {
                return Err(SyntaxError {
                    code: DiagnosticCode::EmptySpec,
                    offset: word.span.start,
                    message: format!(
                        "the set of `{}` is empty; leave the key out",
                        source.text_of(word.span)
                    ),
                    fix: None,
                });
            }
            match key {
                SpecificationKey::Needs => {
                    needs = Some(self.parse_names(source, set_start, "an effect name")?);
                }
                SpecificationKey::Fails => {
                    fails = Some(self.parse_names(source, set_start, "an error type")?);
                }
                SpecificationKey::Requires => {
                    requires = Some(self.parse_conditions(source, set_start)?);
                }
                SpecificationKey::Ensures => {
                    ensures = Some(self.parse_conditions(source, set_start)?);
                }
            }
            last_key = Some(key);
            self.separate(source, TokenKind::RParen, "`,` or `)`")?;
        }
        if last_key.is_none() {
            return Err(SyntaxError {
                code: DiagnosticCode::EmptySpec,
                offset: start,
                message: String::from("`@spec` has no keys; leave it out"),
                fix: None,
            });
        }
        let body = self.span_from(body_start);
        let span = self.span_from(start);
        self.end_line(source)?;
        Ok(Specification {
            needs,
            fails,
            requires,
            ensures,
            body,
            span,
        })
    }

    fn parse_names(
        &mut self,
        source: &SourceFile,
        set_start: usize,
        expected: &str,
    ) -> Result<NameSet, SyntaxError> {
        let mut names = Vec::new();
        while !self.consume(TokenKind::RBrace) {
            names.push(self.expect(source, TokenKind::Ident, expected)?.span);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(NameSet {
            names,
            body: self.span_from(set_start),
        })
    }

    fn parse_conditions(
        &mut self,
        source: &SourceFile,
        set_start: usize,
    ) -> Result<ConditionSet, SyntaxError> {
        let mut conditions = Vec::new();
        while !self.consume(TokenKind::RBrace) {
            conditions.push(self.parse_expression(source)?);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(ConditionSet {
            conditions,
            body: self.span_from(set_start),
        })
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
            fix: None,
        });
    };
    if last_key.is_some_and(|last| last >= key) {
        return Err(SyntaxError {
            code: DiagnosticCode::MisplacedSpecKey,
            offset: word.span.start,
            message: format!(
                "misplaced key `{text}`: each key stands at most once, in the order {KEY_ORDER}"
            ),
            fix: None,
        });
    }
    Ok(key)
}
