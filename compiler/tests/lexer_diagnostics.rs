use std::path::Path;

use otk0::diagnostic::Diagnostic;
use otk0::fix::Fix;
use otk0::lexer::lex;
use otk0::source_file::SourceFile;
use otk0::source_reader::{read_source, source_paths};
use otk0::token_kind::TokenKind;

const CANNOT_START_A_TOKEN: &str = "#$&\\^`~";

fn diagnostics_of(text: &str) -> Vec<Diagnostic> {
    let source = SourceFile::new(String::from("source.otk"), String::from(text));
    match lex(&source) {
        Ok(_) => Vec::new(),
        Err(diagnostics) => diagnostics,
    }
}

fn places_of(text: &str) -> Vec<(&'static str, usize, usize)> {
    places_in(&diagnostics_of(text))
}

fn places_in(diagnostics: &[Diagnostic]) -> Vec<(&'static str, usize, usize)> {
    let mut places = Vec::new();
    for diagnostic in diagnostics {
        places.push((diagnostic.code.code(), diagnostic.line, diagnostic.col));
    }
    places
}

fn fix_of(text: &str) -> Option<Fix> {
    let diagnostics = diagnostics_of(text);
    assert_eq!(diagnostics[0].code.code(), "E0001");
    diagnostics[0].fix.clone()
}

fn kinds_of(text: &str) -> Vec<TokenKind> {
    let source = SourceFile::new(String::from("source.otk"), String::from(text));
    let mut kinds = Vec::new();
    for token in lex(&source).expect("no lexical errors").tokens {
        kinds.push(token.kind);
    }
    kinds
}

#[test]
fn a_closing_brace_also_closes_the_parentheses_opened_inside_it() {
    assert_eq!(
        kinds_of("{ ( [\n}\na"),
        [
            TokenKind::LBrace,
            TokenKind::LParen,
            TokenKind::LBracket,
            TokenKind::RBrace,
            TokenKind::Newline,
            TokenKind::Ident,
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn a_stray_closing_parenthesis_does_not_close_a_brace() {
    assert_eq!(
        kinds_of("( {\n)\na"),
        [
            TokenKind::LParen,
            TokenKind::LBrace,
            TokenKind::RParen,
            TokenKind::Newline,
            TokenKind::Ident,
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn every_lexical_error_of_a_file_is_reported_in_order() {
    assert_eq!(
        places_of("a # b;\n'' \"\\q ${} \\w\"\n\"open\n0x 99999999999999999999\n"),
        [
            ("E0001", 1, 3),
            ("E0001", 1, 6),
            ("E0004", 2, 1),
            ("E0003", 2, 5),
            ("E0005", 2, 8),
            ("E0003", 2, 12),
            ("E0002", 3, 1),
            ("E0007", 4, 1),
            ("E0006", 4, 4),
        ]
    );
}

#[test]
fn a_column_is_one_code_point() {
    assert_eq!(places_of("\"привет\" #\n"), [("E0001", 1, 10)]);
}

#[test]
fn adjacent_non_ascii_characters_are_one_error() {
    assert_eq!(places_of("имя = имя\n"), [("E0001", 1, 1), ("E0001", 1, 7)]);
}

#[test]
fn adjacent_unexpected_characters_are_one_error() {
    assert_eq!(places_of("###\n"), [("E0001", 1, 1)]);
    assert_eq!(places_of("a # b # c\n"), [("E0001", 1, 3), ("E0001", 1, 7)]);
    assert_eq!(
        places_of("#\t#\r\n#\n"),
        [("E0001", 1, 1), ("E0001", 1, 3), ("E0001", 2, 1)]
    );
}

#[test]
fn a_run_of_unexpected_characters_is_shown_as_a_whole() {
    let cases = [
        ("a ### b\n", "unexpected `###`"),
        ("a #$~ b\n", "unexpected `#$~`"),
        ("a #& b\n", "unexpected `#&`"),
        ("a &# b\n", "unexpected `&#`"),
        (
            "a #имя$ b\n",
            "unexpected `#имя$`: only comments and strings may hold non-ASCII characters",
        ),
        (
            "a \\имя b\n",
            "unexpected `\\имя`: only comments and strings may hold non-ASCII characters",
        ),
    ];
    for (text, message) in cases {
        let diagnostics = diagnostics_of(text);
        assert_eq!(places_in(&diagnostics), [("E0001", 1, 3)], "{text}");
        assert_eq!(diagnostics[0].message, message);
    }
}

#[test]
fn a_run_of_unexpected_characters_ends_before_everything_that_starts_a_token() {
    for byte in b'!'..=b'~' {
        let character = char::from(byte);
        let run = if CANNOT_START_A_TOKEN.contains(character) {
            format!("#{character}")
        } else {
            String::from("#")
        };
        let diagnostics = diagnostics_of(&format!("#{character}"));
        assert_eq!(diagnostics[0].message, format!("unexpected `{run}`"));
    }
    assert_eq!(places_of("#&&"), [("E0001", 1, 1)]);
    assert_eq!(diagnostics_of("#&&")[0].message, "unexpected `#`");
}

#[test]
fn a_run_of_semicolons_is_one_error() {
    let diagnostics = diagnostics_of("a;;; b\n");
    assert_eq!(places_in(&diagnostics), [("E0001", 1, 2)]);
    assert_eq!(
        diagnostics[0].message,
        "unexpected `;`: a statement ends at the end of its line"
    );
    assert_eq!(diagnostics[0].fix, None);
}

#[test]
fn semicolons_and_other_unexpected_characters_are_separate_runs() {
    assert_eq!(places_of("#;\n"), [("E0001", 1, 1), ("E0001", 1, 2)]);
    assert_eq!(places_of(";;##\n"), [("E0001", 1, 1), ("E0001", 1, 3)]);
}

#[test]
fn the_only_semicolon_of_a_line_has_a_fix() {
    let fix = Fix::Replace {
        line: 2,
        replace: String::from(";"),
        with: String::new(),
    };
    assert_eq!(fix_of("let a = 1\nlet b = 2;\n"), Some(fix));
}

#[test]
fn a_semicolon_beside_another_one_has_no_fix() {
    assert_eq!(fix_of("let a = 1; // one; two\n"), None);
}

#[test]
fn the_semicolons_of_every_line_are_counted_separately() {
    let mut lines_with_fix = Vec::new();
    for diagnostic in diagnostics_of("a; b;\nc;\nd; e;\nf;\n") {
        if let Some(fix) = diagnostic.fix {
            lines_with_fix.push(fix.line());
        }
    }
    assert_eq!(lines_with_fix, [2, 4]);
}

#[test]
fn other_unexpected_characters_have_no_fix() {
    assert_eq!(fix_of("a # b\n"), None);
}

#[test]
fn control_characters_are_escaped_in_messages() {
    assert_eq!(diagnostics_of("\u{1b}")[0].message, "unexpected `\\u{1b}`");
}

#[test]
fn an_unreadable_byte_is_reported_once_at_its_column() {
    let source = b"// \xd0\xb6\n// \xd0\xb6 \xff \xfe ;\n".to_vec();
    let Err(diagnostics) = SourceFile::decode(String::from("source.otk"), source) else {
        panic!("the bytes are not UTF-8");
    };
    assert_eq!(places_in(&diagnostics), [("E0008", 2, 6)]);
}

#[test]
fn every_prefix_of_a_source_yields_tokens_or_diagnostics() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for directory in ["tests/golden/lex", "tests/compile-fail/lexical"] {
        for path in source_paths(&repository.join(directory)).expect("sources") {
            let bytes = read_source(&path).expect("the source is readable");
            for length in 0..=bytes.len() {
                let decoded = SourceFile::decode(String::from("prefix"), bytes[..length].to_vec());
                if let Ok(source) = decoded
                    && let Err(diagnostics) = lex(&source)
                {
                    assert!(!diagnostics.is_empty());
                }
            }
        }
    }
}
