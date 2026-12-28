use crate::formatter::layout::Layout;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::field_initializer::FieldInitializer;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::syntax_tree::SyntaxTree;

impl Layout {
    pub(super) fn value(&mut self, source: &SourceFile, tree: &SyntaxTree, id: ExpressionId) {
        self.expression(source, tree, id, true);
    }

    pub(super) fn expression(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        id: ExpressionId,
        is_value: bool,
    ) {
        let expression = tree.expression(id);
        match &expression.kind {
            ExpressionKind::Literal(_)
            | ExpressionKind::Name
            | ExpressionKind::Break
            | ExpressionKind::Continue => self.text(source.text_of(expression.span)),
            ExpressionKind::Type(id) => self.type_reference(source, tree, *id),
            ExpressionKind::Vector(elements) => {
                self.text("[");
                for (index, element) in elements.iter().enumerate() {
                    self.separate(index, ", ");
                    self.value(source, tree, *element);
                }
                self.text("]");
            }
            ExpressionKind::Parenthesized(inner) => {
                self.text("(");
                self.value(source, tree, *inner);
                self.text(")");
            }
            ExpressionKind::StructLiteral { name, fields } => {
                self.text(source.text_of(*name));
                self.field_initializers(source, tree, fields);
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => {
                self.value(source, tree, *left);
                self.text(" ");
                self.text(operator.symbol());
                self.text(" ");
                self.value(source, tree, *right);
            }
            ExpressionKind::Unary { operator, operand } => {
                self.text(operator.symbol());
                self.value(source, tree, *operand);
            }
            ExpressionKind::Call { callee, arguments } => {
                self.value(source, tree, *callee);
                self.arguments(source, tree, arguments);
            }
            ExpressionKind::Member { object, name } => {
                self.value(source, tree, *object);
                self.text(".");
                self.text(source.text_of(*name));
            }
            ExpressionKind::Index { collection, index } => {
                self.value(source, tree, *collection);
                self.text("[");
                self.value(source, tree, *index);
                self.text("]");
            }
            ExpressionKind::Propagate(attempted) => {
                self.value(source, tree, *attempted);
                self.text("?");
            }
            ExpressionKind::Try(attempted) => {
                self.text("try ");
                self.value(source, tree, *attempted);
            }
            ExpressionKind::If { .. } => self.conditional(source, tree, id, is_value),
            ExpressionKind::Match {
                moves_subject,
                subject,
                arms,
                body,
            } => {
                self.text(if *moves_subject {
                    "match move "
                } else {
                    "match "
                });
                self.value(source, tree, *subject);
                self.text(" ");
                self.match_arms(source, tree, arms, *body, is_value);
            }
            ExpressionKind::Return(None) => self.text("return"),
            ExpressionKind::Return(Some(value)) => {
                self.text("return ");
                self.value(source, tree, *value);
            }
            ExpressionKind::Fail(error) => {
                self.text("fail ");
                self.value(source, tree, *error);
            }
        }
    }

    fn field_initializers(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        fields: &[FieldInitializer],
    ) {
        if fields.is_empty() {
            self.text(" {}");
            return;
        }
        self.text(" { ");
        for (index, field) in fields.iter().enumerate() {
            self.separate(index, ", ");
            self.text(source.text_of(field.name));
            self.text(": ");
            self.value(source, tree, field.value);
        }
        self.text(" }");
    }

    fn arguments(&mut self, source: &SourceFile, tree: &SyntaxTree, arguments: &[Argument]) {
        self.text("(");
        for (index, argument) in arguments.iter().enumerate() {
            self.separate(index, ", ");
            if let Some(label) = argument.label {
                self.text(source.text_of(label));
                self.text(": ");
            }
            self.passing_mode(argument.mode);
            self.value(source, tree, argument.value);
        }
        self.text(")");
    }

    fn match_arms(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        arms: &[MatchArm],
        body: Span,
        is_value: bool,
    ) {
        if arms.is_empty() {
            self.empty_block(tree, body, body);
            return;
        }
        self.open_block("{", body);
        for arm in arms {
            for (index, pattern) in arm.alternatives.iter().enumerate() {
                self.separate(index, " | ");
                self.pattern(source, tree, pattern);
            }
            self.text(" => ");
            match &arm.body {
                ArmBody::Expression(value) => self.value(source, tree, *value),
                ArmBody::Block(block) => self.block(source, tree, block, is_value),
            }
            self.text(",");
            self.end_line(arm.span.end);
        }
        self.close_block("}", body);
    }
}
