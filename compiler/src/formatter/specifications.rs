use crate::formatter::layout::Layout;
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
        self.append(list_layout(&keys, ["(", ")"], "", specification.body));
        self.end_line(specification.span.end);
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
    layout.append(list_layout(&conditions, ["{", "}"], " ", set.body));
    layout
}

fn list_layout(
    items: &[(Layout, usize)],
    [opening, closing]: [&str; 2],
    padding: &str,
    body: Span,
) -> Layout {
    let mut several_lines = Layout::new();
    several_lines.open_block(opening, body);
    for (item, source_end) in items {
        several_lines.append(item.clone());
        several_lines.text(",");
        several_lines.end_line(*source_end);
    }
    several_lines.close_block(closing, body);
    let [(only_item, _)] = items else {
        return several_lines;
    };
    let mut one_line = Layout::new();
    one_line.text(opening);
    one_line.text(padding);
    one_line.append(only_item.clone());
    one_line.text(padding);
    one_line.text(closing);
    if one_line.is_plain_text() {
        return one_line;
    }
    let mut layout = Layout::new();
    layout.choose(one_line, several_lines);
    layout
}
