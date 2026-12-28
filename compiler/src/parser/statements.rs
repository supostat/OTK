use super::Parser;
use super::expressions::starts_expression;
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::iterated::Iterated;
use crate::syntax::local_variable::LocalVariable;
use crate::syntax::statement::Statement;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn parse_block(&mut self, source: &SourceFile) -> Result<Block, SyntaxError> {
        self.enter("a block")?;
        let start = self.start();
        self.expect(source, TokenKind::LBrace, "`{`")?;
        let mut statements = Vec::new();
        while !self.consume(TokenKind::RBrace) {
            statements.push(self.parse_statement(source)?);
            if self.kind() != TokenKind::RBrace {
                self.expect(source, TokenKind::Newline, "the end of the line or `}`")?;
            }
        }
        self.leave();
        Ok(Block {
            statements,
            span: self.span_from(start),
        })
    }

    fn parse_statement(&mut self, source: &SourceFile) -> Result<StatementId, SyntaxError> {
        let start = self.start();
        let kind = match self.kind() {
            TokenKind::KwLet => {
                self.advance();
                let name = self.parse_name_or_discard(source, "a variable name or `_`")?;
                StatementKind::Let(self.parse_local_variable(source, name)?)
            }
            TokenKind::KwVar => {
                self.advance();
                let name = self
                    .expect(source, TokenKind::Ident, "a variable name")?
                    .span;
                StatementKind::Var(self.parse_local_variable(source, name)?)
            }
            TokenKind::KwWhile => {
                self.advance();
                let condition = self.parse_condition(source)?;
                let body = self.parse_block(source)?;
                StatementKind::While { condition, body }
            }
            TokenKind::KwFor => self.parse_for(source)?,
            TokenKind::KwAssert => {
                self.advance();
                StatementKind::Assert(self.parse_expression(source)?)
            }
            TokenKind::Underscore if self.following_kind(1) == Some(TokenKind::Assign) => {
                return Err(invalid_assignment_target(
                    start,
                    "`_` is not a variable; a value is discarded with `let _ = ...`",
                ));
            }
            kind if starts_expression(kind) => self.parse_expression_statement(source)?,
            _ => return Err(self.unexpected(source, "a statement or `}`")),
        };
        let span = self.span_from(start);
        Ok(self.tree.add_statement(Statement { kind, span }))
    }

    fn parse_name_or_discard(
        &mut self,
        source: &SourceFile,
        expected: &str,
    ) -> Result<Span, SyntaxError> {
        if self.kind() == TokenKind::Underscore {
            Ok(self.advance().span)
        } else {
            Ok(self.expect(source, TokenKind::Ident, expected)?.span)
        }
    }

    fn parse_local_variable(
        &mut self,
        source: &SourceFile,
        name: Span,
    ) -> Result<LocalVariable, SyntaxError> {
        let declared_type = if self.consume(TokenKind::Colon) {
            Some(self.parse_type(source)?)
        } else {
            None
        };
        self.expect(source, TokenKind::Assign, "`=`")?;
        let value = self.parse_expression(source)?;
        Ok(LocalVariable {
            name,
            declared_type,
            value,
        })
    }

    fn parse_for(&mut self, source: &SourceFile) -> Result<StatementKind, SyntaxError> {
        self.advance();
        let name = self.parse_name_or_discard(source, "a variable name or `_`")?;
        self.expect(source, TokenKind::KwIn, "`in`")?;
        let first = self.parse_condition(source)?;
        let iterated = if self.consume(TokenKind::DotDot) {
            Iterated::Range {
                from: first,
                to: self.parse_condition(source)?,
            }
        } else {
            Iterated::Collection(first)
        };
        let body = self.parse_block(source)?;
        Ok(StatementKind::For {
            name,
            iterated,
            body,
        })
    }

    fn parse_expression_statement(
        &mut self,
        source: &SourceFile,
    ) -> Result<StatementKind, SyntaxError> {
        let expression = self.parse_expression(source)?;
        if let Some(operator) = self.compound_operator() {
            return Err(self.reject_compound_assignment(source, expression, operator));
        }
        if self.kind() != TokenKind::Assign {
            return Ok(StatementKind::Expression(expression));
        }
        if !self.is_place(expression) {
            return Err(invalid_assignment_target(
                self.tree.expression(expression).span.start,
                "only a variable, its fields and its elements can be assigned",
            ));
        }
        self.advance();
        Ok(StatementKind::Assign {
            place: expression,
            value: self.parse_expression(source)?,
        })
    }

    pub(super) fn is_place(&self, expression: ExpressionId) -> bool {
        let mut base = expression;
        loop {
            match self.tree.expression(base).kind {
                ExpressionKind::Name => return true,
                ExpressionKind::Member { object, .. } => base = object,
                ExpressionKind::Index { collection, .. } => base = collection,
                _ => return false,
            }
        }
    }
}

fn invalid_assignment_target(offset: usize, message: &str) -> SyntaxError {
    SyntaxError {
        code: DiagnosticCode::InvalidAssignmentTarget,
        offset,
        message: String::from(message),
        fix: None,
    }
}
