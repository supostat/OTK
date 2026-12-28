use crate::formatter::layout::Layout;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::constant::Constant;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::function::Function;
use crate::syntax::parameter::Parameter;
use crate::syntax::passing_mode::PassingMode;
use crate::syntax::refinement::Refinement;
use crate::syntax::specification::Specification;
use crate::syntax::structure::Structure;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax::test_block::TestBlock;

impl Layout {
    pub(super) fn declaration(
        &mut self,
        source: &SourceFile,
        tree: &SyntaxTree,
        declaration: &Declaration,
    ) {
        self.documentation(source, &declaration.documentation);
        if let Some(specification) = specification_of(&declaration.kind) {
            self.specification(source, tree, specification);
        }
        if declaration.is_public {
            self.text("pub ");
        }
        match &declaration.kind {
            DeclarationKind::Constant(constant) => self.constant(source, tree, constant),
            DeclarationKind::Structure(structure) => self.structure(source, tree, structure),
            DeclarationKind::Enumeration(enumeration) => {
                self.enumeration(source, tree, enumeration);
            }
            DeclarationKind::Refinement(refinement) => self.refinement(source, tree, refinement),
            DeclarationKind::Function(function) => self.function(source, tree, function),
            DeclarationKind::Test(test) => self.test(source, tree, test),
        }
        self.end_line(declaration.span.end);
    }

    pub(super) fn passing_mode(&mut self, mode: PassingMode) {
        if let Some(keyword) = mode.keyword() {
            self.text(keyword);
            self.text(" ");
        }
    }

    fn documentation(&mut self, source: &SourceFile, lines: &[Span]) {
        for line in lines {
            self.text(source.text_without_trailing_blanks(*line));
            self.end_line(line.end);
        }
    }

    fn constant(&mut self, source: &SourceFile, tree: &SyntaxTree, constant: &Constant) {
        self.text("const ");
        self.text(source.text_of(constant.name));
        self.declared_type(source, tree, constant.declared_type);
        self.text(" = ");
        self.value(source, tree, constant.value);
    }

    fn structure(&mut self, source: &SourceFile, tree: &SyntaxTree, structure: &Structure) {
        self.text("struct ");
        self.text(source.text_of(structure.name));
        self.text(" ");
        if structure.fields.is_empty() {
            self.empty_block(tree, structure.body, structure.body);
            return;
        }
        self.open_block("{", structure.body);
        for field in &structure.fields {
            self.documentation(source, &field.documentation);
            self.text(source.text_of(field.name));
            self.declared_type(source, tree, field.declared_type);
            self.text(",");
            self.end_line(field.span.end);
        }
        self.close_block("}", structure.body);
    }

    fn enumeration(&mut self, source: &SourceFile, tree: &SyntaxTree, enumeration: &Enumeration) {
        self.text("enum ");
        self.text(source.text_of(enumeration.name));
        self.text(" ");
        if enumeration.variants.is_empty() {
            self.empty_block(tree, enumeration.body, enumeration.body);
            return;
        }
        self.open_block("{", enumeration.body);
        for variant in &enumeration.variants {
            self.documentation(source, &variant.documentation);
            self.text(source.text_of(variant.name));
            if !variant.payload.is_empty() {
                self.text("(");
                self.type_list(source, tree, &variant.payload);
                self.text(")");
            }
            self.text(",");
            self.end_line(variant.span.end);
        }
        self.close_block("}", enumeration.body);
    }

    fn refinement(&mut self, source: &SourceFile, tree: &SyntaxTree, refinement: &Refinement) {
        self.text("type ");
        self.text(source.text_of(refinement.name));
        self.text(" = ");
        self.type_reference(source, tree, refinement.base);
        self.text(" where ");
        self.value(source, tree, refinement.predicate);
    }

    fn function(&mut self, source: &SourceFile, tree: &SyntaxTree, function: &Function) {
        self.text("fn ");
        self.text(source.text_of(function.name));
        let mut parameters = Vec::new();
        for parameter in &function.parameters {
            let mut layout = Layout::new();
            layout.parameter(source, tree, parameter);
            parameters.push((layout, parameter.span.end));
        }
        self.list(tree, ["(", ")"], "", function.parameter_list, parameters);
        if let Some(result) = function.result {
            self.text(" -> ");
            self.type_reference(source, tree, result);
        }
        self.text(" ");
        self.block(source, tree, &function.body, false);
    }

    fn parameter(&mut self, source: &SourceFile, tree: &SyntaxTree, parameter: &Parameter) {
        self.passing_mode(parameter.mode);
        self.text(source.text_of(parameter.name));
        self.declared_type(source, tree, parameter.declared_type);
    }

    fn test(&mut self, source: &SourceFile, tree: &SyntaxTree, test: &TestBlock) {
        self.text("test ");
        self.text(source.text_of(test.name));
        self.text(" ");
        self.block(source, tree, &test.body, false);
    }
}

fn specification_of(kind: &DeclarationKind) -> Option<&Specification> {
    match kind {
        DeclarationKind::Function(function) => function.specification.as_ref(),
        DeclarationKind::Test(test) => test.specification.as_ref(),
        DeclarationKind::Constant(_)
        | DeclarationKind::Structure(_)
        | DeclarationKind::Enumeration(_)
        | DeclarationKind::Refinement(_) => None,
    }
}
