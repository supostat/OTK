use crate::formatter::layout::Layout;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::iterated::Iterated;
use crate::syntax::local_variable::LocalVariable;
use crate::syntax::statement::Statement;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax::syntax_tree::SyntaxTree;

impl Layout {
    pub(super) fn block(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        block: &Block,
        is_value: bool,
    ) {
        let statements = statement_layouts(source, tree, block, is_value);
        self.block_of(tree, block.span, statements, block.span);
    }

    pub(super) fn block_of(
        &mut self,
        tree: &SyntaxTree,
        body: Span,
        statements: Vec<(Layout, usize)>,
        place_of_comments: Span,
    ) {
        if statements.is_empty() {
            self.empty_block(tree, body, place_of_comments);
            return;
        }
        self.open_block("{", body);
        for (statement, source_end) in statements {
            self.append(statement);
            self.end_line(source_end);
        }
        self.close_block("}", body);
    }

    pub(super) fn empty_block(&mut self, tree: &SyntaxTree, body: Span, place_of_comments: Span) {
        if tree.has_comment_within(place_of_comments) {
            self.open_block("{", body);
            self.close_block("}", body);
        } else {
            self.text("{}");
        }
    }

    fn statement(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        statement: &Statement,
        is_value: bool,
    ) {
        match &statement.kind {
            StatementKind::Let(variable) => self.local_variable(source, tree, "let ", variable),
            StatementKind::Var(variable) => self.local_variable(source, tree, "var ", variable),
            StatementKind::Assign { place, value } => {
                self.value(source, tree, *place);
                self.text(" = ");
                self.value(source, tree, *value);
            }
            StatementKind::While { condition, body } => {
                self.text("while ");
                self.value(source, tree, *condition);
                self.text(" ");
                self.block(source, tree, body, false);
            }
            StatementKind::For {
                name,
                iterated,
                body,
            } => {
                self.text("for ");
                self.text(source.text_of(*name));
                self.text(" in ");
                match iterated {
                    Iterated::Collection(collection) => self.value(source, tree, *collection),
                    Iterated::Range { from, to } => {
                        self.value(source, tree, *from);
                        self.text("..");
                        self.value(source, tree, *to);
                    }
                }
                self.text(" ");
                self.block(source, tree, body, false);
            }
            StatementKind::Assert(condition) => {
                self.text("assert ");
                self.value(source, tree, *condition);
            }
            StatementKind::Expression(expression) => {
                self.expression(source, tree, *expression, is_value);
            }
        }
    }

    fn local_variable(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        keyword: &str,
        variable: &LocalVariable,
    ) {
        self.text(keyword);
        self.text(source.text_of(variable.name));
        if let Some(declared_type) = variable.declared_type {
            self.declared_type(source, tree, declared_type);
        }
        self.text(" = ");
        self.value(source, tree, variable.value);
    }
}

pub(super) fn statement_layouts(
    source: &SourceFile,
    tree: &SyntaxTree,
    block: &Block,
    is_value: bool,
) -> Vec<(Layout, usize)> {
    let mut layouts = Vec::new();
    for (index, id) in block.statements.iter().enumerate() {
        let is_last = index + 1 == block.statements.len();
        let statement = tree.statement(*id);
        let mut layout = Layout::new();
        layout.statement(source, tree, statement, is_value && is_last);
        layouts.push((layout, statement.span.end));
    }
    layouts
}
