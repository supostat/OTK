use crate::formatter::layout::Layout;
use crate::source_file::SourceFile;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax::type_id::TypeId;

impl Layout {
    pub(super) fn type_reference(&mut self, source: &SourceFile, tree: &SyntaxTree, id: TypeId) {
        let type_reference = tree.type_reference(id);
        self.text(&source.dotted_text(&type_reference.path));
        if !type_reference.arguments.is_empty() {
            self.text("<");
            self.type_list(source, tree, &type_reference.arguments);
            self.text(">");
        }
    }

    pub(super) fn type_list(&mut self, source: &SourceFile, tree: &SyntaxTree, ids: &[TypeId]) {
        for (index, id) in ids.iter().enumerate() {
            self.separate(index, ", ");
            self.type_reference(source, tree, *id);
        }
    }

    pub(super) fn declared_type(&mut self, source: &SourceFile, tree: &SyntaxTree, id: TypeId) {
        self.text(": ");
        self.type_reference(source, tree, id);
    }
}
