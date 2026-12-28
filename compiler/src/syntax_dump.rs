use crate::dump_node::DumpNode;
use crate::json_text::json_text;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::argument::Argument;
use crate::syntax::arm_body::ArmBody;
use crate::syntax::block::Block;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::else_branch::ElseBranch;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;
use crate::syntax::function::Function;
use crate::syntax::iterated::Iterated;
use crate::syntax::literal::Literal;
use crate::syntax::local_variable::LocalVariable;
use crate::syntax::match_arm::MatchArm;
use crate::syntax::parameter::Parameter;
use crate::syntax::passing_mode::PassingMode;
use crate::syntax::pattern::Pattern;
use crate::syntax::pattern_kind::PatternKind;
use crate::syntax::specification::Specification;
use crate::syntax::statement_id::StatementId;
use crate::syntax::statement_kind::StatementKind;
use crate::syntax::structure::Structure;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax::type_id::TypeId;
use crate::syntax::unary_operator::UnaryOperator;
use crate::text_segment::TextSegment;

pub fn syntax_dump(source: &SourceFile, tree: &SyntaxTree) -> String {
    let mut file = DumpNode::new("file");
    for import in &tree.imports {
        file = file.node(DumpNode::new("import").atom(&source.dotted_text(&import.path)));
    }
    for declaration in &tree.declarations {
        file = file.node(declaration_node(source, tree, declaration));
    }
    let mut dump = String::new();
    file.render(0, &mut dump);
    dump.push('\n');
    dump
}

fn declaration_node(source: &SourceFile, tree: &SyntaxTree, declaration: &Declaration) -> DumpNode {
    match &declaration.kind {
        DeclarationKind::Constant(constant) => {
            declaration_head(source, declaration, "const", constant.name)
                .node(type_node(source, tree, constant.declared_type))
                .node(expression_node(source, tree, constant.value))
        }
        DeclarationKind::Structure(structure) => {
            declaration_head(source, declaration, "struct", structure.name)
                .nodes(field_nodes(source, tree, structure))
        }
        DeclarationKind::Enumeration(enumeration) => {
            declaration_head(source, declaration, "enum", enumeration.name).nodes(variant_nodes(
                source,
                tree,
                enumeration,
            ))
        }
        DeclarationKind::Refinement(refinement) => {
            declaration_head(source, declaration, "refine", refinement.name)
                .node(type_node(source, tree, refinement.base))
                .node(expression_node(source, tree, refinement.predicate))
        }
        DeclarationKind::Function(function) => {
            let head = declaration_head(source, declaration, "fn", function.name);
            function_node(source, tree, head, function)
        }
        DeclarationKind::Test(test) => {
            let head = declaration_head(source, declaration, "test", test.name);
            with_specification(source, tree, head, &test.specification)
                .node(block_node(source, tree, &test.body))
        }
    }
}

fn declaration_head(
    source: &SourceFile,
    declaration: &Declaration,
    head: &'static str,
    name: Span,
) -> DumpNode {
    let mut node = DumpNode::new(head);
    if declaration.is_public {
        node = node.atom("pub");
    }
    node = node.atom(source.text_of(name));
    with_documentation(source, node, &declaration.documentation)
}

fn with_documentation(source: &SourceFile, node: DumpNode, lines: &[Span]) -> DumpNode {
    if lines.is_empty() {
        return node;
    }
    let mut documentation = DumpNode::new("doc");
    for line in lines {
        documentation = documentation.atom(&json_text(documentation_text(source, *line)));
    }
    node.node(documentation)
}

fn documentation_text(source: &SourceFile, line: Span) -> &str {
    let text = &source.text_without_trailing_blanks(line)["///".len()..];
    text.strip_prefix(' ').unwrap_or(text)
}

fn field_nodes(source: &SourceFile, tree: &SyntaxTree, structure: &Structure) -> Vec<DumpNode> {
    let mut nodes = Vec::new();
    for field in &structure.fields {
        let node = DumpNode::new("field").atom(source.text_of(field.name));
        nodes.push(
            with_documentation(source, node, &field.documentation).node(type_node(
                source,
                tree,
                field.declared_type,
            )),
        );
    }
    nodes
}

fn variant_nodes(
    source: &SourceFile,
    tree: &SyntaxTree,
    enumeration: &Enumeration,
) -> Vec<DumpNode> {
    let mut nodes = Vec::new();
    for variant in &enumeration.variants {
        let node = DumpNode::new("variant").atom(source.text_of(variant.name));
        nodes.push(
            with_documentation(source, node, &variant.documentation).nodes(type_nodes(
                source,
                tree,
                &variant.payload,
            )),
        );
    }
    nodes
}

fn function_node(
    source: &SourceFile,
    tree: &SyntaxTree,
    head: DumpNode,
    function: &Function,
) -> DumpNode {
    let mut parameters = DumpNode::new("params");
    for parameter in &function.parameters {
        parameters = parameters.node(parameter_node(source, tree, parameter));
    }
    let mut node = with_specification(source, tree, head, &function.specification).node(parameters);
    if let Some(result) = function.result {
        node = node.node(type_node(source, tree, result));
    }
    node.node(block_node(source, tree, &function.body))
}

fn parameter_node(source: &SourceFile, tree: &SyntaxTree, parameter: &Parameter) -> DumpNode {
    with_passing_mode(DumpNode::new("param"), parameter.mode)
        .atom(source.text_of(parameter.name))
        .node(type_node(source, tree, parameter.declared_type))
}

fn with_passing_mode(node: DumpNode, mode: PassingMode) -> DumpNode {
    match mode.keyword() {
        None => node,
        Some(keyword) => node.atom(keyword),
    }
}

fn with_specification(
    source: &SourceFile,
    tree: &SyntaxTree,
    node: DumpNode,
    specification: &Option<Specification>,
) -> DumpNode {
    let Some(specification) = specification else {
        return node;
    };
    let mut keys = Vec::new();
    for (key, set) in [
        ("needs", &specification.needs),
        ("fails", &specification.fails),
    ] {
        if let Some(set) = set {
            keys.push(name_set_node(source, key, &set.names));
        }
    }
    for (key, set) in [
        ("requires", &specification.requires),
        ("ensures", &specification.ensures),
    ] {
        if let Some(set) = set {
            keys.push(DumpNode::new(key).nodes(expression_nodes(source, tree, &set.conditions)));
        }
    }
    node.node(DumpNode::new("spec").nodes(keys))
}

fn name_set_node(source: &SourceFile, key: &'static str, names: &[Span]) -> DumpNode {
    let mut node = DumpNode::new(key);
    for name in names {
        node = node.atom(source.text_of(*name));
    }
    node
}

fn type_node(source: &SourceFile, tree: &SyntaxTree, id: TypeId) -> DumpNode {
    let type_reference = tree.type_reference(id);
    DumpNode::new("type")
        .atom(&source.dotted_text(&type_reference.path))
        .nodes(type_nodes(source, tree, &type_reference.arguments))
}

fn type_nodes(source: &SourceFile, tree: &SyntaxTree, ids: &[TypeId]) -> Vec<DumpNode> {
    let mut nodes = Vec::new();
    for id in ids {
        nodes.push(type_node(source, tree, *id));
    }
    nodes
}

fn block_node(source: &SourceFile, tree: &SyntaxTree, block: &Block) -> DumpNode {
    let mut node = DumpNode::new("block");
    for statement in &block.statements {
        node = node.node(statement_node(source, tree, *statement));
    }
    node
}

fn statement_node(source: &SourceFile, tree: &SyntaxTree, id: StatementId) -> DumpNode {
    match &tree.statement(id).kind {
        StatementKind::Let(variable) => variable_node(source, tree, "let", variable),
        StatementKind::Var(variable) => variable_node(source, tree, "var", variable),
        StatementKind::Assign { place, value } => DumpNode::new("assign")
            .node(expression_node(source, tree, *place))
            .node(expression_node(source, tree, *value)),
        StatementKind::While { condition, body } => DumpNode::new("while")
            .node(expression_node(source, tree, *condition))
            .node(block_node(source, tree, body)),
        StatementKind::For {
            name,
            iterated,
            body,
        } => DumpNode::new("for")
            .atom(source.text_of(*name))
            .node(iterated_node(source, tree, *iterated))
            .node(block_node(source, tree, body)),
        StatementKind::Assert(condition) => {
            DumpNode::new("assert").node(expression_node(source, tree, *condition))
        }
        StatementKind::Expression(expression) => expression_node(source, tree, *expression),
    }
}

fn variable_node(
    source: &SourceFile,
    tree: &SyntaxTree,
    head: &'static str,
    variable: &LocalVariable,
) -> DumpNode {
    let mut node = DumpNode::new(head).atom(source.text_of(variable.name));
    if let Some(declared_type) = variable.declared_type {
        node = node.node(type_node(source, tree, declared_type));
    }
    node.node(expression_node(source, tree, variable.value))
}

fn iterated_node(source: &SourceFile, tree: &SyntaxTree, iterated: Iterated) -> DumpNode {
    match iterated {
        Iterated::Collection(collection) => expression_node(source, tree, collection),
        Iterated::Range { from, to } => DumpNode::new("range")
            .node(expression_node(source, tree, from))
            .node(expression_node(source, tree, to)),
    }
}

fn expression_nodes(source: &SourceFile, tree: &SyntaxTree, ids: &[ExpressionId]) -> Vec<DumpNode> {
    let mut nodes = Vec::new();
    for id in ids {
        nodes.push(expression_node(source, tree, *id));
    }
    nodes
}

fn expression_node(source: &SourceFile, tree: &SyntaxTree, id: ExpressionId) -> DumpNode {
    let expression = tree.expression(id);
    match &expression.kind {
        ExpressionKind::Literal(literal) => literal_node(source, literal, expression.span),
        ExpressionKind::Name => DumpNode::new("name").atom(source.text_of(expression.span)),
        ExpressionKind::Type(id) => type_node(source, tree, *id),
        ExpressionKind::Vector(elements) => {
            DumpNode::new("vec").nodes(expression_nodes(source, tree, elements))
        }
        ExpressionKind::Parenthesized(inner) => {
            DumpNode::new("paren").node(expression_node(source, tree, *inner))
        }
        ExpressionKind::StructLiteral { name, fields } => {
            let mut node = DumpNode::new("struct-literal").atom(source.text_of(*name));
            for field in fields {
                node = node.node(
                    DumpNode::new("init")
                        .atom(source.text_of(field.name))
                        .node(expression_node(source, tree, field.value)),
                );
            }
            node
        }
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => DumpNode::new("binary")
            .atom(operator.symbol())
            .node(expression_node(source, tree, *left))
            .node(expression_node(source, tree, *right)),
        ExpressionKind::Unary { operator, operand } => DumpNode::new("unary")
            .atom(operator.symbol())
            .node(expression_node(source, tree, *operand)),
        ExpressionKind::Call { callee, arguments } => {
            let mut node = DumpNode::new("call").node(expression_node(source, tree, *callee));
            for argument in arguments {
                node = node.node(argument_node(source, tree, argument));
            }
            node
        }
        ExpressionKind::Member { object, name } => DumpNode::new("member")
            .node(expression_node(source, tree, *object))
            .atom(source.text_of(*name)),
        ExpressionKind::Index { collection, index } => DumpNode::new("index")
            .node(expression_node(source, tree, *collection))
            .node(expression_node(source, tree, *index)),
        ExpressionKind::Propagate(attempted) => {
            DumpNode::new("propagate").node(expression_node(source, tree, *attempted))
        }
        ExpressionKind::Try(attempted) => {
            DumpNode::new("try").node(expression_node(source, tree, *attempted))
        }
        ExpressionKind::If {
            condition,
            then_block,
            else_branch,
        } => {
            let node = DumpNode::new("if")
                .node(expression_node(source, tree, *condition))
                .node(block_node(source, tree, then_block));
            match else_branch {
                None => node,
                Some(ElseBranch::Block(block)) => node.node(block_node(source, tree, block)),
                Some(ElseBranch::If(nested)) => node.node(expression_node(source, tree, *nested)),
            }
        }
        ExpressionKind::Match {
            moves_subject,
            subject,
            arms,
            ..
        } => {
            let mut node = DumpNode::new("match");
            if *moves_subject {
                node = node.atom("move");
            }
            node = node.node(expression_node(source, tree, *subject));
            for arm in arms {
                node = node.node(arm_node(source, tree, arm));
            }
            node
        }
        ExpressionKind::Return(None) => DumpNode::new("return"),
        ExpressionKind::Return(Some(value)) => {
            DumpNode::new("return").node(expression_node(source, tree, *value))
        }
        ExpressionKind::Fail(error) => {
            DumpNode::new("fail").node(expression_node(source, tree, *error))
        }
        ExpressionKind::Break => DumpNode::new("break"),
        ExpressionKind::Continue => DumpNode::new("continue"),
    }
}

fn literal_node(source: &SourceFile, literal: &Literal, span: Span) -> DumpNode {
    let spelling = source.text_of(span);
    match literal {
        Literal::Integer => DumpNode::new("int").atom(spelling),
        Literal::Float => DumpNode::new("float").atom(spelling),
        Literal::Boolean => DumpNode::new("bool").atom(spelling),
        Literal::Byte => DumpNode::new("byte").atom(spelling),
        Literal::Text(segments) if segments.is_empty() => DumpNode::new("text").atom(spelling),
        Literal::Text(segments) => {
            let mut node = DumpNode::new("text");
            for segment in segments {
                node = match segment {
                    TextSegment::Literal(part) => {
                        node.atom(&format!("\"{}\"", source.text_of(*part)))
                    }
                    TextSegment::Path(path) => {
                        node.node(DumpNode::new("path").atom(source.text_of(*path)))
                    }
                };
            }
            node
        }
    }
}

fn argument_node(source: &SourceFile, tree: &SyntaxTree, argument: &Argument) -> DumpNode {
    let mut node = DumpNode::new("arg");
    if let Some(label) = argument.label {
        node = node.node(DumpNode::new("label").atom(source.text_of(label)));
    }
    with_passing_mode(node, argument.mode).node(expression_node(source, tree, argument.value))
}

fn arm_node(source: &SourceFile, tree: &SyntaxTree, arm: &MatchArm) -> DumpNode {
    let mut patterns = Vec::new();
    for pattern in &arm.alternatives {
        patterns.push(pattern_node(source, tree, pattern));
    }
    let node = DumpNode::new("arm");
    let node = if patterns.len() == 1 {
        node.nodes(patterns)
    } else {
        node.node(DumpNode::new("alternatives").nodes(patterns))
    };
    match &arm.body {
        ArmBody::Expression(value) => node.node(expression_node(source, tree, *value)),
        ArmBody::Block(block) => node.node(block_node(source, tree, block)),
    }
}

fn pattern_node(source: &SourceFile, tree: &SyntaxTree, pattern: &Pattern) -> DumpNode {
    match &pattern.kind {
        PatternKind::Anything => DumpNode::new("any"),
        PatternKind::Literal(literal) => literal_node(source, literal, pattern.span),
        PatternKind::NegativeLiteral {
            literal,
            literal_span,
        } => DumpNode::new("unary")
            .atom(UnaryOperator::Negate.symbol())
            .node(literal_node(source, literal, *literal_span)),
        PatternKind::Variant { path, bindings } => {
            let mut node = DumpNode::new("variant-pattern").atom(&source.dotted_text(path));
            for binding in bindings {
                let mut binding_node = DumpNode::new("bind").atom(source.text_of(binding.name));
                if let Some(declared_type) = binding.declared_type {
                    binding_node = binding_node.node(type_node(source, tree, declared_type));
                }
                node = node.node(binding_node);
            }
            node
        }
    }
}
