use crate::formatter::layout::Layout;
use crate::source_file::SourceFile;
use crate::syntax::binding::Binding;
use crate::syntax::pattern::Pattern;
use crate::syntax::pattern_kind::PatternKind;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax::unary_operator::UnaryOperator;

impl Layout {
    pub(super) fn pattern(&mut self, source: &SourceFile, tree: &SyntaxTree, pattern: &Pattern) {
        match &pattern.kind {
            PatternKind::Anything | PatternKind::Literal(_) => {
                self.text(source.text_of(pattern.span));
            }
            PatternKind::NegativeLiteral { literal_span, .. } => {
                self.text(UnaryOperator::Negate.symbol());
                self.text(source.text_of(*literal_span));
            }
            PatternKind::Variant { path, bindings } => {
                self.text(&source.dotted_text(path));
                if !bindings.is_empty() {
                    self.text("(");
                    for (index, binding) in bindings.iter().enumerate() {
                        self.separate(index, ", ");
                        self.binding(source, tree, binding);
                    }
                    self.text(")");
                }
            }
        }
    }

    fn binding(&mut self, source: &SourceFile, tree: &SyntaxTree, binding: &Binding) {
        self.text(source.text_of(binding.name));
        if let Some(declared_type) = binding.declared_type {
            self.declared_type(source, tree, declared_type);
        }
    }
}
