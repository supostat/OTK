use otk0::lexer::lex;
use otk0::parser::parse;
use otk0::source_file::SourceFile;
use otk0::span::Span;
use otk0::syntax::declaration_kind::DeclarationKind;
use otk0::syntax::expression_kind::ExpressionKind;
use otk0::syntax::function::Function;
use otk0::syntax::statement_id::StatementId;
use otk0::syntax::statement_kind::StatementKind;
use otk0::syntax::syntax_tree::SyntaxTree;

const PROGRAM: &str = "\
// first
import std.fs // second

/// Adds.
@spec(requires: { a > 0 })
pub fn add(a: i64, mut b: Vec<i64>) -> i64 { // third
    let total: i64 = (a + 1) * b[0].size()?
    match total {
        // fourth
        Some(x: i64) | None => x,
    }
}
// fifth
";

fn parsed(text: &str) -> (SourceFile, SyntaxTree) {
    let source = SourceFile::new(String::from("source.otk"), String::from(text));
    let lexed = lex(&source).expect("no lexical errors");
    let tree = parse(&source, lexed).expect("no syntax errors");
    (source, tree)
}

fn function_of(tree: &SyntaxTree) -> &Function {
    match &tree.declarations[0].kind {
        DeclarationKind::Function(function) => function,
        other => panic!("expected a function, found {other:?}"),
    }
}

fn texts(source: &SourceFile, spans: &[Span]) -> Vec<String> {
    let mut texts = Vec::new();
    for span in spans {
        texts.push(String::from(source.text_of(*span)));
    }
    texts
}

fn statement_text(source: &SourceFile, tree: &SyntaxTree, id: StatementId) -> String {
    String::from(source.text_of(tree.statement(id).span))
}

#[test]
fn comments_are_kept_in_the_order_of_the_source() {
    let (source, tree) = parsed(PROGRAM);
    assert_eq!(
        texts(&source, &tree.comments),
        ["// first", "// second", "// third", "// fourth", "// fifth"]
    );
}

#[test]
fn declarations_span_from_their_documentation_to_their_last_brace() {
    let (source, tree) = parsed(PROGRAM);
    assert_eq!(source.text_of(tree.imports[0].span), "import std.fs");
    let declaration = source.text_of(tree.declarations[0].span);
    assert!(declaration.starts_with("/// Adds.\n@spec"), "{declaration}");
    assert!(declaration.ends_with("=> x,\n    }\n}"), "{declaration}");
}

#[test]
fn signature_parts_span_their_own_text() {
    let (source, tree) = parsed(PROGRAM);
    let function = function_of(&tree);
    let specification = function.specification.as_ref().expect("a specification");
    assert_eq!(
        source.text_of(specification.span),
        "@spec(requires: { a > 0 })"
    );
    assert_eq!(source.text_of(specification.body), "(requires: { a > 0 })");
    let requires = specification.requires.as_ref().expect("conditions");
    assert_eq!(source.text_of(requires.body), "{ a > 0 }");
    assert_eq!(source.text_of(function.parameters[0].span), "a: i64");
    assert_eq!(
        source.text_of(function.parameters[1].span),
        "mut b: Vec<i64>"
    );
    let vector = tree.type_reference(function.parameters[1].declared_type);
    assert_eq!(source.text_of(vector.span), "Vec<i64>");
}

#[test]
fn expressions_span_their_operands() {
    let (source, tree) = parsed(PROGRAM);
    let statements = &function_of(&tree).body.statements;
    assert_eq!(
        statement_text(&source, &tree, statements[0]),
        "let total: i64 = (a + 1) * b[0].size()?"
    );
    let StatementKind::Let(variable) = &tree.statement(statements[0]).kind else {
        panic!("expected `let`");
    };
    let product = tree.expression(variable.value);
    assert_eq!(source.text_of(product.span), "(a + 1) * b[0].size()?");
    let ExpressionKind::Binary { left, right, .. } = &product.kind else {
        panic!("expected a product");
    };
    assert_eq!(source.text_of(tree.expression(*left).span), "(a + 1)");
    assert_eq!(source.text_of(tree.expression(*right).span), "b[0].size()?");
}

#[test]
fn match_arms_and_patterns_span_their_own_text() {
    let (source, tree) = parsed(PROGRAM);
    let statements = &function_of(&tree).body.statements;
    let StatementKind::Expression(expression) = tree.statement(statements[1]).kind else {
        panic!("expected an expression statement");
    };
    let ExpressionKind::Match { arms, body, .. } = &tree.expression(expression).kind else {
        panic!("expected `match`");
    };
    let body = source.text_of(*body);
    assert!(body.starts_with("{\n        // fourth"), "{body}");
    assert!(body.ends_with("=> x,\n    }"), "{body}");
    assert_eq!(source.text_of(arms[0].span), "Some(x: i64) | None => x");
    assert_eq!(source.text_of(arms[0].alternatives[0].span), "Some(x: i64)");
    assert_eq!(source.text_of(arms[0].alternatives[1].span), "None");
}

#[test]
fn bodies_span_from_brace_to_brace() {
    let (source, tree) = parsed("struct S { a: i64, }\nenum E { A, B }\n");
    let DeclarationKind::Structure(structure) = &tree.declarations[0].kind else {
        panic!("expected `struct`");
    };
    let DeclarationKind::Enumeration(enumeration) = &tree.declarations[1].kind else {
        panic!("expected `enum`");
    };
    assert_eq!(source.text_of(structure.body), "{ a: i64, }");
    assert_eq!(source.text_of(enumeration.body), "{ A, B }");
}

#[test]
fn fields_and_variants_span_from_their_documentation_to_their_types() {
    let (source, tree) =
        parsed("struct S {\n    /// a\n    a: i64,\n}\nenum E {\n    /// B\n    B(i64),\n}\n");
    let DeclarationKind::Structure(structure) = &tree.declarations[0].kind else {
        panic!("expected `struct`");
    };
    let DeclarationKind::Enumeration(enumeration) = &tree.declarations[1].kind else {
        panic!("expected `enum`");
    };
    assert_eq!(
        source.text_of(structure.fields[0].span),
        "/// a\n    a: i64"
    );
    assert_eq!(
        source.text_of(enumeration.variants[0].span),
        "/// B\n    B(i64)"
    );
}

#[test]
fn lists_span_from_their_opening_to_their_closing_delimiter() {
    let text = "\
fn f ( // first
    a: i64,
) -> i64 {
    g ( // second
        [ 1, 2, ], Point { x: 1, // third
        }
    ) . h ( )
}
";
    let (source, tree) = parsed(text);
    let function = function_of(&tree);
    assert_eq!(
        source.text_of(function.parameter_list),
        "( // first\n    a: i64,\n)"
    );
    let mut lists = Vec::new();
    for expression in tree.expressions() {
        match &expression.kind {
            ExpressionKind::Call { body, .. } | ExpressionKind::StructLiteral { body, .. } => {
                lists.push(source.text_of(*body));
            }
            ExpressionKind::Vector(_) => lists.push(source.text_of(expression.span)),
            _ => {}
        }
    }
    let fields = "{ x: 1, // third\n        }";
    let arguments = format!("( // second\n        [ 1, 2, ], Point {fields}\n    )");
    assert_eq!(lists, ["[ 1, 2, ]", fields, &arguments, "( )"]);
}

#[test]
fn a_set_of_names_spans_from_brace_to_brace() {
    let (source, tree) = parsed("@spec(needs: { io, fs, }, fails: { E })\nfn f() {}\n");
    let specification = function_of(&tree).specification.as_ref();
    let specification = specification.expect("a specification");
    let needs = specification.needs.as_ref().expect("effects");
    let fails = specification.fails.as_ref().expect("errors");
    assert_eq!(source.text_of(needs.body), "{ io, fs, }");
    assert_eq!(source.text_of(fails.body), "{ E }");
}
