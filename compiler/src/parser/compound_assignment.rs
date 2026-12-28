use super::Parser;
use crate::diagnostic_code::DiagnosticCode;
use crate::fix::Fix;
use crate::source_file::SourceFile;
use crate::syntax::binary_operator::BinaryOperator;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax_error::SyntaxError;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn compound_operator(&self) -> Option<BinaryOperator> {
        let operator_end = self.current().span.end;
        let touches_equals_sign = self.following(1).is_some_and(|token| {
            token.kind == TokenKind::Assign && token.span.start == operator_end
        });
        BinaryOperator::of_token(self.kind())
            .filter(|operator| operator.is_arithmetic() && touches_equals_sign)
    }

    pub(super) fn parse_compound_assignment(
        &mut self,
        source: &SourceFile,
        target: ExpressionId,
        operator: BinaryOperator,
    ) -> Result<StatementKind, SyntaxError> {
        let mut error = compound_assignment(operator, self.start());
        self.advance();
        self.advance();
        let errors_before_value = self.errors.len();
        let documentation_before_value = self.misplaced_documentation.len();
        match self.parse_expression(source) {
            Ok(value) if matches!(self.kind(), TokenKind::Newline | TokenKind::RBrace) => {
                error.fix = self.plain_assignment(source, target, operator, value);
                self.errors.push(error);
                Ok(StatementKind::Assign {
                    place: target,
                    value,
                })
            }
            _ => {
                self.errors.truncate(errors_before_value);
                self.misplaced_documentation
                    .truncate(documentation_before_value);
                self.skip_documentation_before(self.start());
                Err(error)
            }
        }
    }

    fn plain_assignment(
        &self,
        source: &SourceFile,
        target: ExpressionId,
        operator: BinaryOperator,
        value: ExpressionId,
    ) -> Option<Fix> {
        let target_span = self.tree.expression(target).span;
        let value_span = self.tree.expression(value).span;
        let statement = self.span_from(target_span.start);
        let is_rewritable = self.is_place(target) && !self.tree.has_call_within(target_span);
        if !is_rewritable {
            return None;
        }
        let place = source.text_of(target_span);
        let symbol = operator.symbol();
        let value_text = source.text_of(value_span);
        let plain = if self.needs_parentheses_as_operand(value) {
            format!("{place} = {place} {symbol} ({value_text})")
        } else {
            format!("{place} = {place} {symbol} {value_text}")
        };
        Fix::of_single_occurrence(
            source,
            source.line_of(statement.start),
            source.text_of(statement),
            &plain,
        )
    }

    fn needs_parentheses_as_operand(&self, expression: ExpressionId) -> bool {
        matches!(
            self.tree.expression(expression).kind,
            ExpressionKind::Binary { .. } | ExpressionKind::Try(_)
        )
    }
}

pub(super) fn compound_assignment(operator: BinaryOperator, offset: usize) -> SyntaxError {
    SyntaxError {
        code: DiagnosticCode::CompoundAssignment,
        offset,
        message: format!(
            "there is no `{}=`: OTK has plain assignment only",
            operator.symbol()
        ),
        fix: None,
    }
}
