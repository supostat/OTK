mod conditionals;
mod declarations;
mod expressions;
mod layout;
mod layout_piece;
mod line_writer;
mod lists;
mod patterns;
mod specifications;
mod statements;
mod types;

use crate::formatter::layout::Layout;
use crate::formatter::line_writer::LineWriter;
use crate::source_file::SourceFile;
use crate::syntax::syntax_tree::SyntaxTree;

pub fn formatted_text(source: &SourceFile, tree: &SyntaxTree) -> String {
    let mut writer = LineWriter::new(tree.comments.clone());
    let mut paragraphs = Vec::new();
    if let Some(first) = tree.imports.first() {
        paragraphs.extend(writer.detached_comment_groups(source, first.span.start));
        paragraphs.push(sorted_imports(source, tree, &mut writer));
    }
    for declaration in &tree.declarations {
        paragraphs.extend(writer.detached_comment_groups(source, declaration.span.start));
        let mut layout = Layout::new();
        layout.declaration(source, tree, declaration);
        paragraphs.push(writer.written_text(source, &layout));
    }
    paragraphs.extend(writer.remaining_comment_groups(source));
    paragraphs.join("\n")
}

fn sorted_imports(source: &SourceFile, tree: &SyntaxTree, writer: &mut LineWriter) -> String {
    let mut imports = Vec::new();
    for import in &tree.imports {
        let path = source.dotted_text(&import.path);
        let mut layout = Layout::new();
        layout.text("import ");
        layout.text(&path);
        layout.end_line(import.span.end);
        imports.push((path, writer.written_text(source, &layout)));
    }
    imports.sort_by(|(left, _), (right, _)| left.cmp(right));
    let mut text = String::new();
    for (_, import) in imports {
        text.push_str(&import);
    }
    text
}
