use crate::formatter::layout::Layout;
use crate::formatter::statements::statement_layouts;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::block::Block;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax::syntax_tree::SyntaxTree;

impl Layout {
    pub(super) fn conditional(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        id: ExpressionId,
        is_value: bool,
    ) {
        let branches = branches_of(tree, id);
        let may_stand_on_one_line = is_value && chooses_between_expressions(tree, &branches);
        let mut one_line = Layout::new();
        let mut several_lines = Layout::new();
        for (index, (condition, block)) in branches.iter().enumerate() {
            let mut head = Layout::new();
            head.separate(index, " else ");
            if let Some(condition) = condition {
                head.text("if ");
                head.value(source, tree, *condition);
                head.text(" ");
            }
            let statements = statement_layouts(source, tree, block, is_value);
            if may_stand_on_one_line {
                one_line.append(head.clone());
                one_line.text("{ ");
                for (statement, _) in &statements {
                    one_line.append(statement.clone());
                }
                one_line.text(" }");
            }
            let place_of_comments = Span {
                start: block.span.start,
                end: match branches.get(index + 1) {
                    Some((_, next_block)) => next_block.span.start,
                    None => block.span.end,
                },
            };
            several_lines.append(head);
            several_lines.block_of(tree, block.span, statements, place_of_comments);
        }
        if may_stand_on_one_line {
            self.choose(one_line, several_lines);
        } else {
            self.append(several_lines);
        }
    }
}

fn branches_of(tree: &SyntaxTree, id: ExpressionId) -> Vec<(Option<ExpressionId>, &Block)> {
    let mut branches = Vec::new();
    let mut next = Some(id);
    while let Some(id) = next.take()
        && let ExpressionKind::If {
            condition,
            then_block,
            else_branch,
        } = &tree.expression(id).kind
    {
        branches.push((Some(*condition), then_block));
        match else_branch {
            Some(ElseBranch::If(following)) => next = Some(*following),
            Some(ElseBranch::Block(block)) => branches.push((None, block)),
            None => {}
        }
    }
    branches
}

fn chooses_between_expressions(
    tree: &SyntaxTree,
    branches: &[(Option<ExpressionId>, &Block)],
) -> bool {
    let [(_, first), .., (None, last)] = branches else {
        return false;
    };
    let place_of_branches = Span {
        start: first.span.start,
        end: last.span.end,
    };
    !tree.has_comment_within(place_of_branches)
        && branches
            .iter()
            .all(|(_, block)| is_single_expression(tree, block))
}

fn is_single_expression(tree: &SyntaxTree, block: &Block) -> bool {
    match block.statements.as_slice() {
        [only] => matches!(tree.statement(*only).kind, StatementKind::Expression(_)),
        _ => false,
    }
}
