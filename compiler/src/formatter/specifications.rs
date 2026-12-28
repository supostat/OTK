use crate::formatter::layout::Layout;
use crate::formatter::lists::list_on_one_line;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::condition_set::ConditionSet;
use crate::syntax::name_set::NameSet;
use crate::syntax::specification::Specification;
use crate::syntax::syntax_tree::SyntaxTree;

impl Layout {
    pub(super) fn specification(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        specification: &Specification,
    ) {
        let mut keys = Vec::new();
        for (key, set) in [
            ("needs: ", &specification.needs),
            ("fails: ", &specification.fails),
        ] {
            if let Some(set) = set {
                keys.push((name_set_layout(source, key, set), set.body.end));
            }
        }
        for (key, set) in [
            ("requires: ", &specification.requires),
            ("ensures: ", &specification.ensures),
        ] {
            if let Some(set) = set {
                keys.push((condition_set_layout(source, tree, key, set), set.body.end));
            }
        }
        self.text("@spec");
        self.set(["(", ")"], "", specification.body, keys);
        self.end_line(specification.span.end);
    }

    fn set(
        &mut self,
        delimiters: [&str; 2],
        padding: &str,
        body: Span,
        items: Vec<(Layout, usize)>,
    ) {
        let one_line = if items.len() == 1 {
            list_on_one_line(delimiters, padding, &items)
        } else {
            None
        };
        if let Some(one_line) = &one_line
            && items[0].0.is_plain_text()
        {
            self.text(one_line);
            return;
        }
        let [opening, closing] = delimiters;
        let mut several_lines = Layout::new();
        several_lines.open_block(opening, body);
        several_lines.lines_of_items(items);
        several_lines.close_block(closing, body);
        self.choose(one_line, several_lines, body);
    }
}

fn name_set_layout(source: &SourceFile, key: &str, set: &NameSet) -> Layout {
    let mut names = Vec::new();
    for name in &set.names {
        names.push(source.text_of(*name));
    }
    names.sort_unstable();
    let mut layout = Layout::new();
    layout.text(&format!("{key}{{ {} }}", names.join(", ")));
    layout
}

fn condition_set_layout(
    source: &SourceFile,
    tree: &SyntaxTree,
    key: &str,
    set: &ConditionSet,
) -> Layout {
    let mut conditions = Vec::new();
    for id in &set.conditions {
        let mut condition = Layout::new();
        condition.value(source, tree, *id);
        conditions.push((condition, tree.expression(*id).span.end));
    }
    let mut layout = Layout::new();
    layout.text(key);
    layout.set(["{", "}"], " ", set.body, conditions);
    layout
}
