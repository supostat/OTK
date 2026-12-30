use otk0::diagnostic::Diagnostic;
use otk0::fix::Fix;
use otk0::lexer::lex;
use otk0::parser::parse;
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

fn function_with_pattern(pattern: &str) -> String {
    format!("fn f() {{\n    match a {{ {pattern} => b }}\n}}\n")
}

fn parentheses(count: usize) -> String {
    constant_with(&format!("{}a{}", "(".repeat(count), ")".repeat(count)))
}

fn sum(operators: usize) -> String {
    constant_with(&format!("a{}", " + a".repeat(operators)))
}

fn members(links: usize) -> String {
    constant_with(&format!("a{}", ".b".repeat(links)))
}

fn conditional(else_ifs: usize) -> String {
    constant_with(&format!("if a {{}}{}", " else if a {}".repeat(else_ifs)))
}

fn body_with(statement: &str) -> String {
    format!("fn f() {{\n    {statement}\n}}\n")
}

fn assert_too_deep(text: &str, construct: &str) {
    let diagnostics = diagnostics_of(text);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code.code(), "E0111");
    assert_eq!(
        diagnostics[0].message,
        format!("{construct} goes past the bound of 128 nested levels")
    );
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
        (
            "fn f() {\n    match a { B(-1) => c }\n}\n",
            ("E0104", 2, 17),
        ),
        (
            "fn f() {\n    match a { B(c, -1.5) => c }\n}\n",
            ("E0104", 2, 20),
        ),
        (
            "fn f() {\n    match a { B(-c) => c }\n}\n",
            ("E0101", 2, 17),
        ),
        ("fn f() {\n    match a { -c => c }\n}\n", ("E0101", 2, 16)),
        ("fn f() {\n    a.b += 1\n}\n", ("E0112", 2, 9)),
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
            "/// Text.\nfunc f() {}\n",
            "expected a declaration after its documentation comment, found `func`",
        ),
        (
            "struct A {\n    /// Text.\n    type: i64,\n}\n",
            "expected a field name or `}`, found `type`",
        ),
        (
            "enum A {\n    /// Text.\n    1,\n}\n",
            "expected a variant name or `}`, found `1`",
        ),
        (
            &function_with_pattern("-\"c\""),
            "expected an integer after `-`, found a string",
        ),
        (
            &function_with_pattern("--1"),
            "expected an integer after `-`, found `-`",
        ),
        (
            &function_with_pattern("1 | -c"),
            "expected an integer after `-`, found `c`",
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
fn documentation_inside_a_broken_body_is_not_a_place_to_resume() {
    let text = "struct A {\n    a i64,\n/// b\n    b: i64,\n}\n\n/// f\nfn f() {\n    let = 1\n}\n";
    assert_eq!(places_of(text), [("E0101", 2, 7), ("E0101", 9, 9)]);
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
        [("E0110", 1, 1)]
    );
}

#[test]
fn a_compound_assignment_is_rewritten_as_a_plain_one() {
    let cases = [
        ("x += 1", "x = x + 1"),
        ("x -= y", "x = x - y"),
        ("x *= a + b", "x = x * (a + b)"),
        ("x /= a * b", "x = x / (a * b)"),
        ("x %= -a", "x = x % -a"),
        ("x += (a + b)", "x = x + (a + b)"),
        ("x += try f()", "x = x + (try f())"),
        ("x += f(a + b)", "x = x + f(a + b)"),
        (
            "x += if a { 1 } else { 2 }",
            "x = x + if a { 1 } else { 2 }",
        ),
        ("a.b[(i + 1)] -= 1", "a.b[(i + 1)] = a.b[(i + 1)] - 1"),
    ];
    for (compound, plain) in cases {
        let text = body_with(&format!("{compound} // why"));
        let diagnostics = diagnostics_of(&text);
        assert_eq!(diagnostics.len(), 1, "{text}{diagnostics:?}");
        assert_eq!(diagnostics[0].code.code(), "E0112", "{text}");
        let fix = Fix::Replace {
            line: 2,
            replace: String::from(compound),
            with: String::from(plain),
        };
        assert_eq!(diagnostics[0].fix, Some(fix), "{text}");
        assert_eq!(places_of(&text.replace(compound, plain)), [], "{plain}");
    }
}

#[test]
fn a_compound_assignment_that_cannot_be_rewritten_has_no_fix() {
    let cases = [
        ("x += f(\n        1,\n    )", 7),
        ("v[f()] += 1", 12),
        ("v[if a { f() } else { 1 }] += 1", 32),
        ("f().a += 1", 11),
        ("a + b += 1", 11),
        ("x +=", 7),
        ("x += f(,)", 7),
        ("x += 1 y", 7),
        ("match a { 1 => x += 1, }", 22),
        ("while x += 1 {}", 13),
        ("let x += 1", 11),
        ("(x += 1)", 8),
    ];
    for (statement, column) in cases {
        let text = body_with(statement);
        assert_eq!(places_of(&text), [("E0112", 2, column)], "{text}");
        assert_eq!(diagnostics_of(&text)[0].fix, None, "{text}");
    }
}

#[test]
fn the_code_around_a_compound_assignment_does_not_hide_its_fix() {
    for statement in ["f()\n    x += 1", "if a { x += 1 }"] {
        let diagnostics = diagnostics_of(&body_with(statement));
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert!(diagnostics[0].fix.is_some(), "{diagnostics:?}");
    }
}

#[test]
fn a_compound_assignment_whose_text_stands_twice_on_its_line_is_replaced_with_its_neighbours() {
    let cases = [
        (
            "if a { x += 1 } else { x += 1 }",
            vec![
                ("{ x += 1 } ", "{ x = x + 1 } "),
                ("e { x += 1 }", "e { x = x + 1 }"),
            ],
        ),
        (
            "if a { x += 1 } else { xx += 1 }",
            vec![(" x += 1 ", " x = x + 1 "), ("xx += 1", "xx = xx + 1")],
        ),
        ("x += 1 // x += 10", vec![("x += 1 ", "x = x + 1 ")]),
    ];
    for (statement, fixes) in cases {
        let text = body_with(statement);
        let mut expected = Vec::new();
        for (replace, with) in fixes {
            expected.push(Some(Fix::Replace {
                line: 2,
                replace: String::from(replace),
                with: String::from(with),
            }));
        }
        let mut found = Vec::new();
        for diagnostic in diagnostics_of(&text) {
            assert_eq!(diagnostic.code.code(), "E0112", "{text}");
            found.push(diagnostic.fix);
        }
        assert_eq!(found, expected, "{text}");
    }
}

#[test]
fn every_compound_assignment_of_a_function_is_reported() {
    let text = "\
fn f(mut a: i64) {
    a += 1
    if a > 1 {
        a -= 2
    }
    match a {
        1 => {
            a *= 3
        }
    }
}

test \"t\" {
    b /= 4
}
";
    assert_eq!(
        places_of(text),
        [
            ("E0112", 2, 7),
            ("E0112", 4, 11),
            ("E0112", 8, 15),
            ("E0112", 14, 7),
        ]
    );
}

#[test]
fn a_compound_assignment_in_the_value_of_another_one_is_reported_after_it() {
    let text = body_with("x += if a {\n        y -= 1\n        y\n    } else { 2 }");
    assert_eq!(places_of(&text), [("E0112", 2, 7), ("E0112", 3, 11)]);
}

#[test]
fn a_compound_assignment_that_does_not_end_as_a_statement_is_the_last_error_of_its_declaration() {
    let statements = [
        "x +=",
        "x += )",
        "x += 1 y",
        "x += if a { y += 1 } else { ) }",
        "x += (a /// b\n    + )",
        "x += k(y += 1)",
        "x += /// b\n    )",
    ];
    for statement in statements {
        let text = format!(
            "fn f() {{\n    {statement}\n    /// c\n    z += 1\n    let = 1\n}}\n\nfn g() {{\n    x += 1\n}}\n"
        );
        let line_in_g = text.lines().count() - 1;
        assert_eq!(
            places_of(&text),
            [("E0112", 2, 7), ("E0112", line_in_g, 7)],
            "{text}"
        );
    }
}

#[test]
fn the_errors_before_a_compound_assignment_without_a_value_are_kept() {
    let text = body_with("a += 1\n    /// b\n    c += )");
    assert_eq!(
        places_of(&text),
        [("E0112", 2, 7), ("E0110", 3, 5), ("E0112", 4, 7)]
    );
}

#[test]
fn a_compound_assignment_inside_an_expression_is_the_last_error_of_its_declaration() {
    let text = body_with("a += 1\n    k(x += 1)\n    b += 1");
    assert_eq!(places_of(&text), [("E0112", 2, 7), ("E0112", 3, 9)]);
}

#[test]
fn nothing_is_reported_after_an_error_without_a_known_end() {
    let text = "\
fn f() {
    /// a
    x += 1
    let = 2
    y += 3
    /// b
    let = 4
}

fn g() {
    z += 5
}
";
    assert_eq!(
        places_of(text),
        [
            ("E0110", 2, 5),
            ("E0112", 3, 7),
            ("E0101", 4, 9),
            ("E0112", 11, 7),
        ]
    );
}

#[test]
fn only_an_arithmetic_operator_that_touches_the_equals_sign_is_compound() {
    for statement in ["x + = 1", "x &&= 1", "x ||= 1"] {
        assert_eq!(places_of(&body_with(statement)), [("E0101", 2, 9)]);
    }
}

#[test]
fn literals_that_are_no_patterns_are_named() {
    let float = "a float literal is not a pattern; compare the value in an `if`";
    let interpolation =
        "a string with an interpolation is not a pattern; compare the value in an `if`";
    let cases = [
        ("3.5", 15, float),
        ("-3.5", 15, float),
        ("1 | - 3.5", 19, float),
        ("\"x${y}\"", 15, interpolation),
    ];
    for (pattern, column, message) in cases {
        let text = function_with_pattern(pattern);
        assert_eq!(places_of(&text), [("E0113", 2, column)], "{text}");
        assert_eq!(message_of(&text), message, "{text}");
    }
    for pattern in ["C(3.5)", "C(-3.5)", "C(\"x${y}\")"] {
        let text = function_with_pattern(pattern);
        assert_eq!(places_of(&text), [("E0104", 2, 17)], "{text}");
    }
}

#[test]
fn an_interpolation_in_the_name_of_a_test_does_not_end_the_declaration() {
    let text = "test \"a ${b} c\" {\n    x += 1\n    let = 1\n}\n\ntest \"${d}\" {}\n";
    assert_eq!(
        places_of(text),
        [
            ("E0114", 1, 6),
            ("E0112", 2, 7),
            ("E0101", 3, 9),
            ("E0114", 6, 6),
        ]
    );
    assert_eq!(places_of("test \"a \\${b} c\" {}\n"), []);
    assert_eq!(
        message_of("test \"${b}\" {}\n"),
        "the name of a test is fixed text: it holds no interpolation `${...}`"
    );
}

#[test]
fn an_enum_without_variants_is_reported_at_its_name() {
    let text = "pub enum Empty {\n    // Full,\n}\n\nfn f() {\n    x += 1\n}\n";
    assert_eq!(places_of(text), [("E0115", 1, 10), ("E0112", 6, 7)]);
    assert_eq!(
        message_of("enum Empty {}\n"),
        "the enum `Empty` has no variants: an enum has at least one"
    );
    assert_eq!(places_of("enum Full { Only }\n\nstruct Empty {}\n"), []);
}

#[test]
fn documentation_that_belongs_to_nothing_is_misplaced() {
    let cases = [
        ("fn f() {\n    /// a\n    /// b\n    c\n}\n", (2, 5)),
        ("fn f() {\n/// a\n/// b\n    c\n}\n", (2, 1)),
        ("fn f() {\n    c\n    /// a\n}\n", (3, 5)),
        (
            "fn f() {\n    match a {\n        b => c\n        /// d\n    }\n}\n",
            (4, 9),
        ),
        ("/// a\n/// b\nimport c\n", (1, 1)),
        ("struct A {\n    b: i64,\n    /// c\n    /// d\n}\n", (3, 5)),
        ("struct A {\n    b: i64\n    /// c\n}\n", (3, 5)),
        ("enum A {\n    B,\n    /// c\n}\n", (3, 5)),
        ("enum A {\n    B\n    /// c\n}\n", (3, 5)),
        ("const A: i64 = 1\n\n/// b\n/// c\n", (3, 1)),
        ("const A: i64 = b +\n/// c\n    d\n", (2, 1)),
        ("@spec(needs: { a })\n/// b\nfn f() {}\n", (2, 1)),
        (
            "@spec(\n    /// a\n    needs: { b },\n)\nfn f() {}\n",
            (2, 5),
        ),
    ];
    for (text, (line, column)) in cases {
        assert_eq!(places_of(text), [("E0110", line, column)], "{text}");
    }
}

#[test]
fn documentation_after_code_on_its_line_is_misplaced() {
    let cases = [
        ("const A: i64 = 1 /// a\nconst B: i64 = 2\n", (1, 18)),
        ("import a /// b\nimport c\n", (1, 10)),
        ("fn f() {} /// a\nfn g() {}\n", (1, 11)),
        ("struct A { /// b\n    c: i64,\n}\n", (1, 12)),
        (
            "struct A {\n    b: i64, /// b\n    /// c\n    c: i64,\n}\n",
            (2, 13),
        ),
        ("struct A {\n    b: i64 /// b\n}\n", (2, 12)),
        ("enum A { /// b\n    B,\n}\n", (1, 10)),
        ("enum A {\n    B, /// b\n    C,\n}\n", (2, 8)),
        ("fn f() {\n    a + /// b\n    c\n}\n", (2, 9)),
        ("fn f() {\n    a( /// b\n        c,\n    )\n}\n", (2, 8)),
    ];
    for (text, (line, column)) in cases {
        assert_eq!(places_of(text), [("E0110", line, column)], "{text}");
    }
}

#[test]
fn an_error_after_misplaced_documentation_is_reported_as_well() {
    let cases = [
        (
            "fn f() {\n    /// a\n    x += 1\n}\n",
            [("E0110", 2, 5), ("E0112", 3, 7)],
        ),
        (
            "fn f() {\n    /// a\n    const B: i64 = 1\n}\n",
            [("E0110", 2, 5), ("E0101", 3, 5)],
        ),
        ("/// a\n}\n", [("E0110", 1, 1), ("E0101", 2, 1)]),
        (
            "struct A {\n    b: i64, /// b\n    c i64,\n}\n",
            [("E0110", 2, 13), ("E0101", 3, 7)],
        ),
        (
            "fn f() {\n    a\n    /// b\n",
            [("E0110", 3, 5), ("E0101", 4, 1)],
        ),
        (
            "@spec(needs: { a })\n/// b\nfn f( {}\n",
            [("E0110", 2, 1), ("E0101", 3, 7)],
        ),
        (
            "/// a\nimport b\n/// c\nimport d\n",
            [("E0110", 1, 1), ("E0110", 3, 1)],
        ),
        (
            "fn f() {\n    let x /// a\n    /// b\n    y\n}\n",
            [("E0110", 2, 11), ("E0101", 2, 16)],
        ),
        (
            "fn f() {\n    x /// a\n        += )\n}\n",
            [("E0110", 2, 7), ("E0112", 3, 9)],
        ),
        (
            "@spec(needs: { /// a\n})\nfn f() {}\n",
            [("E0107", 1, 7), ("E0110", 1, 16)],
        ),
        (
            "struct A {\n    b: i64,\n    /// c\n",
            [("E0110", 3, 5), ("E0101", 4, 1)],
        ),
        (
            "fn f() {\n/// a\n    )\n}\n",
            [("E0110", 2, 1), ("E0101", 3, 5)],
        ),
    ];
    for (text, places) in cases {
        assert_eq!(places_of(text), places, "{text}");
    }
}

#[test]
fn documentation_of_a_declaration_after_an_unfinished_one_is_not_misplaced() {
    let cases = [
        ("const A: i64 =\n/// a\nfn f() {}\n", vec![("E0101", 2, 1)]),
        (
            "const A: i64 = 1 +\n/// a\n/// b\nfn f() { x += 1 }\n",
            vec![("E0101", 2, 1), ("E0112", 4, 12)],
        ),
        (
            "@spec(needs: { a })\n/// b\nconst A: i64 = 1\n",
            vec![("E0101", 2, 1)],
        ),
    ];
    for (text, places) in cases {
        assert_eq!(places_of(text), places, "{text}");
    }
}

#[test]
fn a_documented_line_after_a_failed_declaration_is_read_as_a_declaration() {
    let cases = [
        (
            "const = 1\n/// a\nfnn f() {}\n/// b\nx = 1\n",
            vec![("E0101", 1, 7), ("E0101", 3, 1), ("E0101", 5, 1)],
        ),
        (
            "fn f() {\n    let = )\n    /// a\n    b\n}\n/// c\nfnn g() {}\n",
            vec![("E0101", 2, 9), ("E0101", 7, 1)],
        ),
        (
            "fn f() {\n    let = 1\n/// a\n    b\n}\n",
            vec![("E0101", 2, 9)],
        ),
        ("const = 1 + /// a\nfn f() {}\n", vec![("E0101", 1, 7)]),
    ];
    for (text, places) in cases {
        assert_eq!(places_of(text), places, "{text}");
    }
}

#[test]
fn misplaced_documentation_reads_like_an_ordinary_comment() {
    let statements = [
        "x = 1 /// a\n    y",
        "x = 1 /// a\n    /// b\n    y",
        "x = 1 /// a\n    -y",
        "x = 1 /// a\n    (y).z()",
        "f(a /// b\n        + c)",
        "f(a, /// b\n        c)",
        "f(\n        /// b\n        name: a,\n    )",
        "f(name /// b\n        : a)",
        "x = a + /// b\n        c",
        "x = a\n        /// b\n        .c()",
        "x = a /// b\n        .c()",
        "let v = Vec<i64> /// b\n    w",
        "let v = Vec< /// b\n        i64>\n    w",
        "let v = Map<Str, /// b\n        i64>\n    w",
        "let v = Map<Str,\n        /// b\n        Vec<i64>>\n    w",
        "if a { /// b\n        c\n    }",
        "match a {\n        b => c /// d\n    }",
        "match a {\n        /// d\n        b => c,\n    }",
        "return /// a\n    b",
        "while a { /// b\n    }",
    ];
    for statement in statements {
        let documented = body_with(&format!("{statement}\n    z += 1"));
        let commented = documented.replace("///", "// ");
        let mut expected = places_of(&commented);
        let (before, _) = documented
            .split_once("///")
            .expect("a documentation comment");
        let line = before.lines().count();
        let column = before.lines().last().expect("a line").len() + 1;
        expected.insert(0, ("E0110", line, column));
        assert_eq!(places_of(&documented), expected, "{documented}");
        assert_eq!(
            expected.last(),
            Some(&("E0112", documented.lines().count() - 1, 7))
        );
    }
}

#[test]
fn every_group_of_misplaced_documentation_is_reported() {
    let text = "/// a\nimport b\n\nfn f() {\n    /// c\n}\n\n/// d\n";
    assert_eq!(
        places_of(text),
        [("E0110", 1, 1), ("E0110", 5, 5), ("E0110", 8, 1)]
    );
}

#[test]
fn documentation_of_a_declaration_after_an_unclosed_body_is_not_misplaced() {
    let text = "fn f() {\n    if a {\n}\n\n/// g\nfn g() {}\n\nfn h() {\n    let = 1\n}\n";
    assert_eq!(places_of(text), [("E0101", 5, 1), ("E0101", 9, 9)]);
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
    let cases = [
        (parentheses(depth), "an expression"),
        (constant_with(&"return ".repeat(depth)), "an expression"),
        (constant_with(&"[".repeat(depth)), "an expression"),
        (
            constant_with(&"match a { b => ".repeat(depth)),
            "an expression",
        ),
        (constant_with(&"-".repeat(depth)), "a unary operator"),
        (constant_with(&"if a { ".repeat(depth)), "an `if`"),
        (format!("const A: {}i64\n", "Vec<".repeat(depth)), "a type"),
        (sum(depth), "a chain of binary operators"),
        (members(depth), "a chain of postfix operations"),
        (
            constant_with(&format!("a{}", "?".repeat(depth))),
            "a chain of postfix operations",
        ),
        (conditional(depth), "a chain of `else if`"),
    ];
    for (text, construct) in cases {
        assert_too_deep(&text, construct);
    }
}

#[test]
fn parentheses_nest_up_to_the_bound() {
    assert_eq!(places_of(&parentheses(127)), []);
    assert_too_deep(&parentheses(128), "an expression");
}

#[test]
fn binary_operators_chain_up_to_the_bound() {
    assert_eq!(places_of(&sum(127)), []);
    assert_too_deep(&sum(128), "a chain of binary operators");
}

#[test]
fn postfix_operations_chain_up_to_the_bound() {
    assert_eq!(places_of(&members(127)), []);
    assert_too_deep(&members(128), "a chain of postfix operations");
}

#[test]
fn else_if_chains_up_to_the_bound() {
    assert_eq!(places_of(&conditional(125)), []);
    assert_too_deep(&conditional(126), "a chain of `else if`");
}

#[test]
fn try_adds_no_level() {
    let with_try = |text: String| text.replace("= ", "= try ");
    assert_eq!(places_of(&with_try(parentheses(127))), []);
    assert_too_deep(&with_try(parentheses(128)), "an expression");
}

#[test]
fn too_deep_nesting_is_reported_where_the_bound_is_crossed() {
    let value_column = "const A: i64 = ".len() + 1;
    let cases = [
        (parentheses(128), value_column + 128),
        (sum(128), value_column + "a".len() + 127 * " + a".len() + 1),
        (members(128), value_column + "a".len() + 127 * ".b".len()),
        (
            conditional(126),
            value_column + "if a {}".len() + 125 * " else if a {}".len() + " else ".len(),
        ),
    ];
    for (text, column) in cases {
        assert_eq!(places_of(&text), [("E0111", 1, column)], "{text}");
    }
}

#[test]
fn chains_inside_the_first_operand_count_towards_the_bound() {
    let mut value = String::from("a");
    for _ in 0..5 {
        value = format!("({value}{})", " + a".repeat(30));
    }
    assert_too_deep(&constant_with(&value), "a chain of binary operators");
}

#[test]
fn chains_side_by_side_do_not_add_up() {
    let chain = format!("a{}", " + a".repeat(100));
    let vector = constant_with(&format!("[{chain}, {chain}, {chain}]"));
    assert_eq!(places_of(&vector), []);
}
