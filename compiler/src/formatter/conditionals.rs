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

type Branch<'tree> = (Option<ExpressionId>, &'tree Block);

impl Layout {
    pub(super) fn conditional(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        id: ExpressionId,
        is_value: bool,
    ) {
        let branches = branches_of(tree, id);
        let mut heads = Vec::new();
        let mut bodies = Vec::new();
        for (index, (condition, block)) in branches.iter().enumerate() {
            let mut head = Layout::new();
            head.separate(index, " else ");
            if let Some(condition) = condition {
                head.text("if ");
                head.value(source, tree, *condition);
                head.text(" ");
            }
            heads.push(head);
            bodies.push(statement_layouts(source, tree, block, is_value));
        }
        let place_of_branches = place_of(&branches);
        let one_line = if is_value && chooses_between_expressions(tree, &branches) {
            text_of_branches(&heads, &bodies)
        } else {
            None
        };
        let places_of_comments = places_of_comments(&branches, &heads);
        let mut several_lines = Layout::new();
        for (index, (head, body)) in heads.into_iter().zip(bodies).enumerate() {
            let (_, block) = branches[index];
            several_lines.append(head);
            several_lines.block_of(tree, block.span, body, places_of_comments[index]);
        }
        self.choose(one_line, several_lines, place_of_branches);
    }
}

fn text_of_branches(heads: &[Layout], bodies: &[Vec<(Layout, usize)>]) -> Option<String> {
    let mut line = String::new();
    for (head, body) in heads.iter().zip(bodies) {
        line.push_str(&head.text_of_one_line()?);
        line.push_str("{ ");
        for (statement, _) in body {
            line.push_str(&statement.text_of_one_line()?);
        }
        line.push_str(" }");
    }
    Some(line)
}

fn places_of_comments(branches: &[Branch], heads: &[Layout]) -> Vec<Span> {
    let mut places = Vec::new();
    for (index, (_, block)) in branches.iter().enumerate() {
        let end = match branches.get(index + 1) {
            Some((_, next_block)) => heads[index + 1]
                .first_line_end()
                .unwrap_or(next_block.span.start),
            None => block.span.end,
        };
        places.push(Span {
            start: block.span.start,
            end,
        });
    }
    places
}

fn place_of(branches: &[Branch]) -> Span {
    Span {
        start: branches[0].1.span.start,
        end: branches[branches.len() - 1].1.span.end,
    }
}

fn branches_of(tree: &SyntaxTree, id: ExpressionId) -> Vec<Branch<'_>> {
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

fn chooses_between_expressions(tree: &SyntaxTree, branches: &[Branch]) -> bool {
    let has_final_else = matches!(branches, [_, .., (None, _)]);
    has_final_else
        && !tree.has_comment_within(place_of(branches))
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
