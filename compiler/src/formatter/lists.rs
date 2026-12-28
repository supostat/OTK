use crate::formatter::layout::Layout;
use crate::span::Span;
use crate::syntax::syntax_tree::SyntaxTree;

impl Layout {
    pub(super) fn list(
        &mut self,
        tree: &SyntaxTree,
        delimiters: [&str; 2],
        padding: &str,
        body: Span,
        items: Vec<(Layout, usize)>,
    ) {
        let [opening, closing] = delimiters;
        let has_comment = tree.has_comment_within(body);
        if items.is_empty() && !has_comment {
            self.text(opening);
            self.text(closing);
            return;
        }
        let one_line = if has_comment {
            None
        } else {
            list_on_one_line(delimiters, padding, &items)
        };
        let mut several_lines = Layout::new();
        several_lines.open_list(opening, body);
        several_lines.lines_of_items(items);
        several_lines.close_block(closing, body);
        self.choose(one_line, several_lines, body);
    }

    pub(super) fn lines_of_items(&mut self, items: Vec<(Layout, usize)>) {
        for (item, source_end) in items {
            self.append(item);
            self.text(",");
            self.end_line(source_end);
        }
    }
}

pub(super) fn list_on_one_line(
    [opening, closing]: [&str; 2],
    padding: &str,
    items: &[(Layout, usize)],
) -> Option<String> {
    let mut texts = Vec::new();
    for (item, _) in items {
        texts.push(item.text_of_one_line()?);
    }
    let items = texts.join(", ");
    Some(format!("{opening}{padding}{items}{padding}{closing}"))
}
