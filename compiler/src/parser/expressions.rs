use super::{Parser, check_level, starts_with_uppercase};
use crate::built_in_generic_type::is_built_in_generic_type;
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::syntax::argument::Argument;
use crate::syntax::binary_operator::BinaryOperator;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression::Expression;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::field_initializer::FieldInitializer;
use crate::syntax::literal::Literal;
use crate::syntax::passing_mode::PassingMode;
use crate::syntax::unary_operator::UnaryOperator;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

const BINARY_CHAIN: &str = "a chain of binary operators";

impl Parser {
    pub(super) fn parse_expression(
        &mut self,
        source: &SourceFile,
    ) -> Result<ExpressionId, SyntaxError> {
        self.enter("an expression")?;
        let start = self.start();
        let expression = if self.consume(TokenKind::KwTry) {
            let attempted = self.parse_binary(source, BinaryOperator::LOWEST_PRECEDENCE)?;
            self.add_expression(ExpressionKind::Try(attempted), start)
        } else {
            self.parse_binary(source, BinaryOperator::LOWEST_PRECEDENCE)?
        };
        self.leave();
        Ok(expression)
    }

    pub(super) fn parse_condition(
        &mut self,
        source: &SourceFile,
    ) -> Result<ExpressionId, SyntaxError> {
        let enclosing_level = self.condition_level.replace(self.open_delimiters);
        let condition = self.parse_expression(source)?;
        self.condition_level = enclosing_level;
        Ok(condition)
    }

    pub(super) fn parse_passing_mode(&mut self) -> PassingMode {
        if self.consume(TokenKind::KwMut) {
            PassingMode::Mutable
        } else if self.consume(TokenKind::KwMove) {
            PassingMode::Move
        } else {
            PassingMode::ReadOnly
        }
    }

    pub(super) fn parse_literal(&mut self) -> Option<Literal> {
        let literal = match self.kind() {
            TokenKind::Int => Literal::Integer,
            TokenKind::Float => Literal::Float,
            TokenKind::KwTrue | TokenKind::KwFalse => Literal::Boolean,
            TokenKind::Byte => Literal::Byte,
            TokenKind::Text => Literal::Text(self.lexed.segments_of(self.current()).to_vec()),
            _ => return None,
        };
        self.advance();
        Some(literal)
    }

    fn add_expression(&mut self, kind: ExpressionKind, start: usize) -> ExpressionId {
        let span = self.span_from(start);
        self.tree.add_expression(Expression { kind, span })
    }

    fn parse_binary(
        &mut self,
        source: &SourceFile,
        lowest_precedence: u8,
    ) -> Result<ExpressionId, SyntaxError> {
        let start = self.start();
        let deepest_nesting_before = self.begin_chain();
        let mut left = self.parse_unary(source)?;
        while let Some(operator) = self.binary_operator()
            && operator.precedence() >= lowest_precedence
        {
            self.extend_chain(BINARY_CHAIN, self.start())?;
            self.advance();
            self.enter(BINARY_CHAIN)?;
            let right = self.parse_binary(source, operator.precedence() + 1)?;
            self.leave();
            left = self.add_expression(
                ExpressionKind::Binary {
                    operator,
                    left,
                    right,
                },
                start,
            );
            if operator.is_comparison() {
                self.reject_chained_comparison()?;
            }
        }
        self.end_chain(deepest_nesting_before);
        Ok(left)
    }

    fn binary_operator(&self) -> Option<BinaryOperator> {
        if self.compound_operator().is_some() {
            None
        } else {
            BinaryOperator::of_token(self.kind())
        }
    }

    fn reject_chained_comparison(&self) -> Result<(), SyntaxError> {
        match BinaryOperator::of_token(self.kind()) {
            Some(operator) if operator.is_comparison() => Err(SyntaxError {
                code: DiagnosticCode::ChainedComparison,
                offset: self.start(),
                message: format!(
                    "comparisons do not chain: `{}` needs parentheses or `&&`",
                    operator.symbol()
                ),
                fix: None,
            }),
            _ => Ok(()),
        }
    }

    fn parse_unary(&mut self, source: &SourceFile) -> Result<ExpressionId, SyntaxError> {
        let Some(operator) = UnaryOperator::of_token(self.kind()) else {
            return self.parse_postfix(source);
        };
        self.enter("a unary operator")?;
        let start = self.advance().span.start;
        let operand = self.parse_unary(source)?;
        self.leave();
        Ok(self.add_expression(ExpressionKind::Unary { operator, operand }, start))
    }

    fn parse_postfix(&mut self, source: &SourceFile) -> Result<ExpressionId, SyntaxError> {
        let start = self.start();
        let deepest_nesting_before = self.begin_chain();
        let mut expression = self.parse_primary(source)?;
        loop {
            let link_start = self.start();
            let Some(kind) = self.parse_suffix(source, expression)? else {
                break;
            };
            expression = self.add_expression(kind, start);
            self.extend_chain("a chain of postfix operations", link_start)?;
        }
        self.end_chain(deepest_nesting_before);
        Ok(expression)
    }

    fn parse_suffix(
        &mut self,
        source: &SourceFile,
        base: ExpressionId,
    ) -> Result<Option<ExpressionKind>, SyntaxError> {
        let kind = match self.kind() {
            TokenKind::Dot => {
                self.advance();
                let name = self.expect(source, TokenKind::Ident, "a field or method name")?;
                ExpressionKind::Member {
                    object: base,
                    name: name.span,
                }
            }
            TokenKind::LBracket => {
                self.advance();
                let index = self.parse_expression(source)?;
                self.expect(source, TokenKind::RBracket, "`]`")?;
                ExpressionKind::Index {
                    collection: base,
                    index,
                }
            }
            TokenKind::LParen => {
                let body_start = self.start();
                ExpressionKind::Call {
                    callee: base,
                    arguments: self.parse_arguments(source)?,
                    body: self.span_from(body_start),
                }
            }
            TokenKind::Question => {
                self.advance();
                ExpressionKind::Propagate(base)
            }
            _ => return Ok(None),
        };
        Ok(Some(kind))
    }

    fn parse_arguments(&mut self, source: &SourceFile) -> Result<Vec<Argument>, SyntaxError> {
        let mut arguments = Vec::new();
        self.advance();
        while !self.consume(TokenKind::RParen) {
            arguments.push(self.parse_argument(source)?);
            self.separate(source, TokenKind::RParen, "`,` or `)`")?;
        }
        Ok(arguments)
    }

    fn parse_argument(&mut self, source: &SourceFile) -> Result<Argument, SyntaxError> {
        let start = self.start();
        let has_label =
            self.kind() == TokenKind::Ident && self.following_kind(1) == Some(TokenKind::Colon);
        let label = if has_label {
            let name = self.advance().span;
            self.advance();
            Some(name)
        } else {
            None
        };
        let mode = self.parse_passing_mode();
        let value = self.parse_expression(source)?;
        Ok(Argument {
            label,
            mode,
            value,
            span: self.span_from(start),
        })
    }

    fn parse_primary(&mut self, source: &SourceFile) -> Result<ExpressionId, SyntaxError> {
        let start = self.start();
        if let Some(literal) = self.parse_literal() {
            return Ok(self.add_expression(ExpressionKind::Literal(literal), start));
        }
        let kind = match self.kind() {
            TokenKind::KwIf => return self.parse_if(source, "an `if`"),
            TokenKind::Ident => self.parse_name(source)?,
            TokenKind::KwSelf => {
                self.advance();
                ExpressionKind::Name
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expression(source)?;
                self.expect(source, TokenKind::RParen, "`)`")?;
                ExpressionKind::Parenthesized(inner)
            }
            TokenKind::LBracket => self.parse_vector(source)?,
            TokenKind::KwMatch => self.parse_match(source)?,
            TokenKind::KwReturn => {
                self.advance();
                if starts_expression(self.kind()) {
                    ExpressionKind::Return(Some(self.parse_expression(source)?))
                } else {
                    ExpressionKind::Return(None)
                }
            }
            TokenKind::KwFail => {
                self.advance();
                ExpressionKind::Fail(self.parse_expression(source)?)
            }
            TokenKind::KwBreak => {
                self.advance();
                ExpressionKind::Break
            }
            TokenKind::KwContinue => {
                self.advance();
                ExpressionKind::Continue
            }
            TokenKind::KwTry => return Err(self.unexpected(source, "an operand in parentheses")),
            _ => return Err(self.unexpected(source, "an expression")),
        };
        Ok(self.add_expression(kind, start))
    }

    fn parse_name(&mut self, source: &SourceFile) -> Result<ExpressionKind, SyntaxError> {
        let name = self.current();
        let has_type_arguments = self.following_kind(1) == Some(TokenKind::Less)
            && is_built_in_generic_type(source.text_of(name.span));
        if has_type_arguments {
            return Ok(ExpressionKind::Type(self.parse_type(source)?));
        }
        let is_before_brace = self.following_kind(1) == Some(TokenKind::LBrace)
            && starts_with_uppercase(source, name);
        let is_in_condition = self.condition_level == Some(self.open_delimiters);
        if is_before_brace && !is_in_condition {
            return self.parse_struct_literal(source);
        }
        if is_before_brace && self.is_field_after_brace(source) {
            return Err(SyntaxError {
                code: DiagnosticCode::StructLiteralInCondition,
                offset: name.span.start,
                message: format!(
                    "the literal of `{}` needs parentheses here: `{{` opens the block",
                    source.text_of(name.span)
                ),
                fix: None,
            });
        }
        self.advance();
        Ok(ExpressionKind::Name)
    }

    fn is_field_after_brace(&self, source: &SourceFile) -> bool {
        let is_lowercase_name = self.following(2).is_some_and(|token| {
            token.kind == TokenKind::Ident && !starts_with_uppercase(source, token)
        });
        is_lowercase_name && self.following_kind(3) == Some(TokenKind::Colon)
    }

    fn parse_struct_literal(&mut self, source: &SourceFile) -> Result<ExpressionKind, SyntaxError> {
        let name = self.advance().span;
        let mut fields = Vec::new();
        let body_start = self.advance().span.start;
        while !self.consume(TokenKind::RBrace) {
            let field_name = self
                .expect(source, TokenKind::Ident, "a field name or `}`")?
                .span;
            self.expect(source, TokenKind::Colon, "`:` and a value")?;
            let value = self.parse_expression(source)?;
            fields.push(FieldInitializer {
                name: field_name,
                value,
                span: self.span_from(field_name.start),
            });
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(ExpressionKind::StructLiteral {
            name,
            fields,
            body: self.span_from(body_start),
        })
    }

    fn parse_vector(&mut self, source: &SourceFile) -> Result<ExpressionKind, SyntaxError> {
        let mut elements = Vec::new();
        self.advance();
        while !self.consume(TokenKind::RBracket) {
            elements.push(self.parse_expression(source)?);
            self.separate(source, TokenKind::RBracket, "`,` or `]`")?;
        }
        Ok(ExpressionKind::Vector(elements))
    }

    fn parse_if(
        &mut self,
        source: &SourceFile,
        construct: &str,
    ) -> Result<ExpressionId, SyntaxError> {
        self.enter(construct)?;
        let level_of_condition = self.nesting + 1;
        check_level(level_of_condition, construct, self.start())?;
        let start = self.advance().span.start;
        let condition = self.parse_condition(source)?;
        let then_block = self.parse_block(source)?;
        let else_branch = if !self.consume(TokenKind::KwElse) {
            None
        } else if self.kind() == TokenKind::KwIf {
            Some(ElseBranch::If(
                self.parse_if(source, "a chain of `else if`")?,
            ))
        } else {
            Some(ElseBranch::Block(self.parse_block(source)?))
        };
        self.leave();
        Ok(self.add_expression(
            ExpressionKind::If {
                condition,
                then_block,
                else_branch,
            },
            start,
        ))
    }

    fn parse_match(&mut self, source: &SourceFile) -> Result<ExpressionKind, SyntaxError> {
        self.advance();
        let moves_subject = self.consume(TokenKind::KwMove);
        let subject = self.parse_condition(source)?;
        let mut arms = Vec::new();
        let body_start = self.expect(source, TokenKind::LBrace, "`{`")?.span.start;
        while !self.consume(TokenKind::RBrace) {
            arms.push(self.parse_match_arm(source)?);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(ExpressionKind::Match {
            moves_subject,
            subject,
            arms,
            body: self.span_from(body_start),
        })
    }
}

pub(super) fn starts_expression(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Ident
            | TokenKind::Int
            | TokenKind::Float
            | TokenKind::Byte
            | TokenKind::Text
            | TokenKind::KwTrue
            | TokenKind::KwFalse
            | TokenKind::KwSelf
            | TokenKind::KwTry
            | TokenKind::KwIf
            | TokenKind::KwMatch
            | TokenKind::KwReturn
            | TokenKind::KwFail
            | TokenKind::KwBreak
            | TokenKind::KwContinue
            | TokenKind::LParen
            | TokenKind::LBracket
            | TokenKind::Not
            | TokenKind::Minus
    )
}
