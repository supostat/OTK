use crate::span::Span;
use crate::syntax::declaration::Declaration;
use crate::syntax::expression::Expression;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::import::Import;
use crate::syntax::statement::Statement;
use crate::syntax::statement_id::StatementId;
use crate::syntax::type_id::TypeId;
use crate::syntax::type_reference::TypeReference;

#[derive(Debug)]
pub struct SyntaxTree {
    pub imports: Vec<Import>,
    pub declarations: Vec<Declaration>,
    pub comments: Vec<Span>,
    expressions: Vec<Expression>,
    statements: Vec<Statement>,
    types: Vec<TypeReference>,
}

impl SyntaxTree {
    pub fn new(comments: Vec<Span>) -> SyntaxTree {
        SyntaxTree {
            imports: Vec::new(),
            declarations: Vec::new(),
            comments,
            expressions: Vec::new(),
            statements: Vec::new(),
            types: Vec::new(),
        }
    }

    pub fn has_comment_within(&self, span: Span) -> bool {
        let next = self
            .comments
            .partition_point(|comment| comment.start < span.start);
        self.comments
            .get(next)
            .is_some_and(|comment| comment.start < span.end)
    }

    pub fn has_call_within(&self, span: Span) -> bool {
        self.expressions
            .iter()
            .rev()
            .take_while(|expression| expression.span.start >= span.start)
            .any(|expression| {
                expression.span.end <= span.end
                    && matches!(expression.kind, ExpressionKind::Call { .. })
            })
    }

    pub fn add_expression(&mut self, expression: Expression) -> ExpressionId {
        self.expressions.push(expression);
        ExpressionId(self.expressions.len() - 1)
    }

    pub fn add_statement(&mut self, statement: Statement) -> StatementId {
        self.statements.push(statement);
        StatementId(self.statements.len() - 1)
    }

    pub fn add_type(&mut self, type_reference: TypeReference) -> TypeId {
        self.types.push(type_reference);
        TypeId(self.types.len() - 1)
    }

    pub fn expressions(&self) -> &[Expression] {
        &self.expressions
    }

    pub fn expression(&self, id: ExpressionId) -> &Expression {
        &self.expressions[id.0]
    }

    pub fn statement(&self, id: StatementId) -> &Statement {
        &self.statements[id.0]
    }

    pub fn type_reference(&self, id: TypeId) -> &TypeReference {
        &self.types[id.0]
    }
}
