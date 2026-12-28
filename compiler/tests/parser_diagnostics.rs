use otk0::diagnostic::Diagnostic;
use otk0::lexer::lex;
use otk0::parser::{MAXIMUM_NESTING, parse};
use otk0::source_file::SourceFile;

fn diagnostics_of(text: &str) -> Vec<Diagnostic> {
    let source = SourceFile::new(String::from("source.otk"), String::from(text));
    let lexed = lex(&source).expect("no lexical errors");
    match parse(&source, lexed) {
        Ok(_) => Vec::new(),
        Err(diagnostics) => diagnostics,
    }
}

fn places_of(text: &str) -> Vec<(&'static str, usize, usize)> {
    let mut places = Vec::new();
    for diagnostic in diagnostics_of(text) {
        places.push((diagnostic.code.code(), diagnostic.line, diagnostic.col));
    }
    places
}

fn message_of(text: &str) -> String {
    let diagnostics = diagnostics_of(text);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    diagnostics[0].message.clone()
}

fn constant_with(value: &str) -> String {
    format!("const A: i64 = {value}\n")
}

#[test]
fn errors_point_at_their_columns() {
    let cases = [
        ("const A: i64 = b c\n", ("E0101", 1, 18)),
        ("const A: bool = b < c < d\n", ("E0102", 1, 23)),
        ("fn f() {\n    if P { x: 1 } == p {}\n}\n", ("E0103", 2, 8)),
        ("fn f() {\n    match a { B(1) => c }\n}\n", ("E0104", 2, 17)),
        ("@spec(throws: { A })\nfn f() {}\n", ("E0105", 1, 7)),
        (
            "@spec(fails: { A }, needs: { b })\nfn f() {}\n",
            ("E0106", 1, 21),
        ),
        ("@spec()\nfn f() {}\n", ("E0107", 1, 1)),
        ("@spec(needs: {})\nfn f() {}\n", ("E0107", 1, 7)),
        ("fn f() {}\nimport a\n", ("E0108", 2, 1)),
        ("fn f() {\n    a + b = 1\n}\n", ("E0109", 2, 5)),
    ];
    for (text, place) in cases {
        assert_eq!(places_of(text), [place], "{text}");
    }
}

#[test]
fn unexpected_tokens_name_what_was_expected_and_what_was_found() {
    let cases = [
        (
            "const A: i64 =",
            "expected an expression, found the end of the file",
        ),
        (
            "fn f()\n{}\n",
            "expected `->` or `{`, found the end of the line",
        ),
        (
            "const A: i64 = b \"c\"\n",
            "expected the end of the line, found a string",
        ),
        (
            "fn f() {\n    /// Text.\n}\n",
            "expected a statement or `}`, found a documentation comment",
        ),
        (
            "struct A { type: i64 }\n",
            "expected a field name or `}`, found `type`",
        ),
        (
            "fn f() {\n    a b\n}\n",
            "expected the end of the line or `}`, found `b`",
        ),
        (
            "const A: i64 = b + try c()\n",
            "expected an operand in parentheses, found `try`",
        ),
        ("let a = 1\n", "expected a declaration, found `let`"),
        (
            "pub test \"a\" {}\n",
            "expected a constant, a type or a function, found `test`",
        ),
        (
            "@spec(needs: { a })\nstruct A {}\n",
            "expected a function or a test, found `struct`",
        ),
        (
            "@spec(needs: { a })\npub struct A {}\n",
            "expected a function, found `struct`",
        ),
        (
            "/// Text.\nimport a\n",
            "expected a declaration after its documentation comment, found `import`",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(message_of(text), message, "{text}");
    }
}

#[test]
fn a_type_with_arguments_ends_a_line_like_a_type_without_them() {
    let places = [
        ("fn f() -> TYPE\n{\n}\n", ("E0101", 1)),
        ("const A: TYPE\n= 1\n", ("E0101", 1)),
        ("fn f() {\n    let a: TYPE\n    = 1\n}\n", ("E0101", 2)),
        ("fn f() {\n    var a: TYPE\n    = 1\n}\n", ("E0101", 2)),
        ("type A = TYPE\nwhere self > 0\n", ("E0101", 1)),
        ("struct A {\n    a: TYPE\n    b: i64,\n}\n", ("E0101", 2)),
        ("fn f() {\n    let a = TYPE\n    (b) = 1\n}\n", ("E0109", 3)),
        ("fn f() {\n    let a = TYPE\n    [b] = 1\n}\n", ("E0109", 3)),
        ("fn f() {\n    let a = TYPE\n    -b = 1\n}\n", ("E0109", 3)),
    ];
    for (text, (code, line)) in places {
        let message = message_of(&text.replace("TYPE", "i64"));
        for type_name in ["i64", "Vec<i64>", "Map<Str, Vec<i64>>"] {
            let text = text.replace("TYPE", type_name);
            let diagnostics = diagnostics_of(&text);
            assert_eq!(diagnostics.len(), 1, "{text}{diagnostics:?}");
            assert_eq!(diagnostics[0].code.code(), code, "{text}");
            assert_eq!(diagnostics[0].line, line, "{text}");
            assert_eq!(diagnostics[0].message, message, "{text}");
        }
    }
}

#[test]
fn a_type_with_its_closing_bracket_on_its_own_line_ends_that_line() {
    let text = "fn f() -> Vec<\n    i64\n>\n{\n}\n";
    assert_eq!(places_of(text), [("E0101", 3, 2)]);
    assert_eq!(message_of(text), "expected `{`, found the end of the line");
}

#[test]
fn every_broken_declaration_gives_one_diagnostic() {
    let text = "\
import std.
import std.fs

const A i64 = 1

fn f() {
    let = 1
    let = 2
}

fn correct() {}

fn g( {
    a
}

struct B { x i64 }
";
    assert_eq!(
        places_of(text),
        [
            ("E0101", 2, 1),
            ("E0101", 4, 9),
            ("E0101", 7, 9),
            ("E0101", 13, 7),
            ("E0101", 17, 14),
        ]
    );
}

#[test]
fn parsing_resumes_after_a_body_without_its_closing_brace() {
    let text = "fn f() {\n    if a {\n}\n\nfn g() {}\n\nfn h() {\n    let = 1\n}\n";
    assert_eq!(places_of(text), [("E0101", 5, 1), ("E0101", 8, 9)]);
}

#[test]
fn parsing_resumes_in_a_file_that_is_indented_as_a_whole() {
    let text = "  fn f() {\n    let = 1\n  }\n  fn g() {\n    let = 2\n  }\n";
    assert_eq!(places_of(text), [("E0101", 2, 9), ("E0101", 5, 9)]);
}

#[test]
fn a_declaration_inside_a_broken_body_is_not_a_place_to_resume() {
    let text = "fn f() {\n    let = 1\n    fn g() {\n        let = 2\n    }\n}\n";
    assert_eq!(places_of(text), [("E0101", 2, 9)]);
}

#[test]
fn a_broken_spec_and_its_function_are_one_declaration() {
    let text = "@spec(throws: { A })\npub fn f() {\n    let = 1\n}\n\nfn g() {\n    let = 2\n}\n";
    assert_eq!(places_of(text), [("E0105", 1, 7), ("E0101", 7, 9)]);
}

#[test]
fn an_error_inside_a_spec_is_not_a_place_to_resume() {
    let text = "@spec(\n    needs: { a },\n    @: { b },\n)\nfn f() {}\n";
    assert_eq!(places_of(text), [("E0101", 3, 5)]);
}

#[test]
fn a_broken_body_after_a_spec_does_not_hide_the_next_function() {
    let text = "@spec(needs: { a })\nfn f() {\n    let = 1\n}\n\nfn g() {\n    let = 2\n}\n";
    assert_eq!(places_of(text), [("E0101", 3, 9), ("E0101", 7, 9)]);
}

#[test]
fn a_broken_spec_without_a_function_does_not_hide_the_next_declaration() {
    let text = "@spec(throws: { A })\nstruct B { x i64 }\n\nfn g() {\n    let = 2\n}\n";
    assert_eq!(
        places_of(text),
        [("E0105", 1, 7), ("E0101", 2, 14), ("E0101", 5, 9)]
    );
}

#[test]
fn imports_after_something_that_is_no_declaration_are_not_misplaced() {
    assert_eq!(places_of("imprt a\nimport b\n"), [("E0101", 1, 1)]);
    assert_eq!(
        places_of("/// Text.\nimport a\nimport b\n"),
        [("E0101", 2, 1)]
    );
}

#[test]
fn every_misplaced_import_is_reported() {
    let text = "import a\nconst A: i64 = 1\nimport b\nimport c\n";
    assert_eq!(places_of(text), [("E0108", 3, 1), ("E0108", 4, 1)]);
}

#[test]
fn a_broken_declaration_does_not_make_the_imports_after_it_misplaced() {
    let text = "const\nimport a\nimport b\n";
    assert_eq!(places_of(text), [("E0101", 1, 6)]);
}

#[test]
fn an_unclosed_parenthesis_does_not_spoil_the_declarations_after_it() {
    let text = "\
fn f((a: i64) {}

const A: i64 = 1
const B: i64 = 2

@spec(needs: { a })
fn g() {}

fn h() {
    let = 1
}
";
    assert_eq!(places_of(text), [("E0101", 1, 6), ("E0101", 10, 9)]);
}

#[test]
fn deep_nesting_is_an_error_and_not_a_crash() {
    let depth = 100_000;
    let texts = [
        constant_with(&format!("{}a{}", "(".repeat(depth), ")".repeat(depth))),
        constant_with(&format!("{}a", "-".repeat(depth))),
        constant_with(&format!("a{}", " + a".repeat(depth))),
        constant_with(&format!("a{}", ".b".repeat(depth))),
        constant_with(&format!("a{}", "?".repeat(depth))),
        constant_with(&"return ".repeat(depth)),
        constant_with(&format!("{}a", "[".repeat(depth))),
        constant_with(&format!("if a {{}}{}", " else if a {}".repeat(depth))),
        constant_with(&"if a { ".repeat(depth)),
        constant_with(&"match a { b => ".repeat(depth)),
        format!("const A: {}i64\n", "Vec<".repeat(depth)),
    ];
    for text in texts {
        let message = message_of(&text);
        assert_eq!(message, "expected at most 128 nested levels, found more");
    }
}

#[test]
fn nesting_up_to_the_limit_is_accepted() {
    let sum = constant_with(&format!("a{}", " + a".repeat(MAXIMUM_NESTING - 2)));
    assert_eq!(places_of(&sum), []);
    let parentheses = MAXIMUM_NESTING - 1;
    let nested = constant_with(&format!(
        "{}a{}",
        "(".repeat(parentheses),
        ")".repeat(parentheses)
    ));
    assert_eq!(places_of(&nested), []);
}

#[test]
fn chains_inside_the_first_operand_count_towards_the_limit() {
    let mut value = String::from("a");
    for _ in 0..5 {
        value = format!("({value}{})", " + a".repeat(30));
    }
    let message = message_of(&constant_with(&value));
    assert_eq!(message, "expected at most 128 nested levels, found more");
}

#[test]
fn chains_side_by_side_do_not_add_up() {
    let chain = format!("a{}", " + a".repeat(100));
    let vector = constant_with(&format!("[{chain}, {chain}, {chain}]"));
    assert_eq!(places_of(&vector), []);
}
