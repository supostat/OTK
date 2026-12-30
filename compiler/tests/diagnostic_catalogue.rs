use std::path::Path;

use otk0::diagnostic::Diagnostic;
use otk0::diagnostic_code::DiagnosticCode;
use otk0::fix::Fix;
use otk0::source_reader::{read_source, source_paths};

const MARKER: &str = "// expect-error: ";

fn marked_codes() -> Vec<String> {
    let suite = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/compile-fail");
    let mut codes = Vec::new();
    for path in source_paths(&suite).expect("compile-fail cases") {
        let bytes = read_source(&path).expect("the case is readable");
        let text = String::from_utf8_lossy(&bytes);
        for line in text.lines() {
            if let Some((_, code)) = line.split_once(MARKER) {
                codes.push(String::from(code));
            }
        }
    }
    codes
}

fn diagnostic(message: &str, fix: Option<Fix>) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::UnexpectedCharacter,
        file: String::from("src/main.otk"),
        line: 3,
        col: 14,
        message: String::from(message),
        fix,
    }
}

fn semicolon_fix() -> Option<Fix> {
    Some(Fix::Replace {
        line: 3,
        replace: String::from(";"),
        with: String::new(),
    })
}

fn specification_fix() -> Option<Fix> {
    Some(Fix::Insert {
        line: 4,
        insert: String::from("@spec(needs: { fs })"),
    })
}

fn key_deletion() -> Option<Fix> {
    Some(Fix::Delete {
        line: 4,
        delete: String::from("    needs: { net }, // \"net\""),
    })
}

#[test]
fn codes_and_kinds_are_permanent() {
    let mut catalogue = Vec::new();
    for code in DiagnosticCode::ALL {
        catalogue.push((code.code(), code.kind()));
    }
    assert_eq!(
        catalogue,
        [
            ("E0001", "unexpected_character"),
            ("E0002", "unterminated_string"),
            ("E0003", "invalid_escape"),
            ("E0004", "invalid_byte_literal"),
            ("E0005", "invalid_interpolation"),
            ("E0006", "integer_out_of_range"),
            ("E0007", "malformed_number"),
            ("E0008", "invalid_utf8"),
            ("E0101", "unexpected_token"),
            ("E0102", "chained_comparison"),
            ("E0103", "struct_literal_in_condition"),
            ("E0104", "nested_pattern"),
            ("E0105", "unknown_spec_key"),
            ("E0106", "misplaced_spec_key"),
            ("E0107", "empty_spec"),
            ("E0108", "import_after_declaration"),
            ("E0109", "invalid_assignment_target"),
            ("E0110", "misplaced_documentation"),
            ("E0111", "nesting_too_deep"),
            ("E0112", "compound_assignment"),
            ("E0113", "invalid_pattern_literal"),
            ("E0114", "interpolated_test_name"),
            ("E0115", "empty_enum"),
            ("E0201", "unknown_module"),
            ("E0202", "unknown_imported_type"),
            ("E0203", "import_cycle"),
            ("E0204", "duplicate_name"),
            ("E0205", "unknown_name"),
            ("E0206", "unknown_type"),
            ("E0207", "private_name"),
            ("E0208", "unknown_member"),
            ("E0209", "type_mismatch"),
            ("E0210", "invalid_type_arguments"),
            ("E0211", "recursive_type"),
            ("E0212", "type_not_inferred"),
            ("E0213", "undefined_operation"),
            ("E0214", "not_callable"),
            ("E0215", "not_a_value"),
            ("E0216", "wrong_argument_count"),
            ("E0217", "missing_field"),
            ("E0218", "non_exhaustive_match"),
            ("E0219", "invalid_pattern"),
            ("E0220", "missing_return"),
            ("E0221", "misplaced_method"),
            ("E0222", "invalid_constant"),
            ("E0223", "outside_of_loop"),
            ("E0224", "literal_out_of_range"),
            ("E0225", "invalid_refinement_base"),
            ("E0301", "effect_not_declared"),
            ("E0302", "unknown_effect"),
            ("E0303", "unused_effect"),
            ("E0304", "effect_in_condition"),
            ("E0401", "error_not_declared"),
            ("E0402", "error_not_handled"),
            ("E0403", "unused_error"),
            ("E0404", "call_cannot_fail"),
            ("E0405", "not_a_call"),
            ("E0701", "invalid_name"),
            ("E0702", "shadowed_name"),
            ("E0703", "unused_name"),
            ("E0704", "unused_value"),
            ("E0705", "wrong_argument_name"),
            ("E0706", "unreachable_code"),
        ]
    );
}

#[test]
fn every_code_has_a_compile_fail_case() {
    let marked_codes = marked_codes();
    for code in DiagnosticCode::ALL {
        assert!(
            marked_codes.iter().any(|marked| marked == code.code()),
            "{} has no compile-fail case",
            code.code()
        );
    }
}

#[test]
fn json_has_the_fields_of_the_specification_in_their_order() {
    assert_eq!(
        diagnostic("unexpected `;`", semicolon_fix()).to_json(),
        concat!(
            r#"{"code":"E0001","kind":"unexpected_character","severity":"error","#,
            r#""file":"src/main.otk","line":3,"col":14,"message":"unexpected `;`","#,
            r#""fix":{"line":3,"replace":";","with":""}}"#
        )
    );
}

#[test]
fn json_of_a_new_line_names_the_line_after_it() {
    let json = diagnostic("no `fs`", specification_fix()).to_json();
    assert!(
        json.ends_with(r#","message":"no `fs`","fix":{"line":4,"insert":"@spec(needs: { fs })"}}"#),
        "{json}"
    );
}

#[test]
fn json_of_a_deleted_line_holds_the_whole_line() {
    let json = diagnostic("no `net`", key_deletion()).to_json();
    assert!(
        json.ends_with(
            r#","message":"no `net`","fix":{"line":4,"delete":"    needs: { net }, // \"net\""}}"#
        ),
        "{json}"
    );
}

#[test]
fn json_without_a_fix_has_no_fix_field() {
    assert_eq!(
        diagnostic("unexpected `#`", None).to_json(),
        concat!(
            r#"{"code":"E0001","kind":"unexpected_character","severity":"error","#,
            r#""file":"src/main.otk","line":3,"col":14,"message":"unexpected `#`"}"#
        )
    );
}

#[test]
fn json_strings_are_escaped() {
    let json = diagnostic("\" \\ \n \t \r \u{0} \u{1f} ж", None).to_json();
    assert!(
        json.ends_with(r#""message":"\" \\ \n \t \r \u0000 \u001f ж"}"#),
        "{json}"
    );
}

#[test]
fn text_form_names_place_code_kind_and_message() {
    assert_eq!(
        diagnostic("unexpected `#`", None).to_text(),
        "src/main.otk:3:14: error[E0001] unexpected_character: unexpected `#`"
    );
}

#[test]
fn text_form_shows_the_fix_on_its_own_line() {
    assert_eq!(
        diagnostic("unexpected `;`", semicolon_fix()).to_text(),
        concat!(
            "src/main.otk:3:14: error[E0001] unexpected_character: unexpected `;`\n",
            "  fix: on line 3 replace `;` with ``"
        )
    );
}

#[test]
fn text_form_shows_a_new_line_with_the_line_after_it() {
    assert_eq!(
        diagnostic("no `fs`", specification_fix()).to_text(),
        concat!(
            "src/main.otk:3:14: error[E0001] unexpected_character: no `fs`\n",
            "  fix: before line 4 insert `@spec(needs: { fs })`"
        )
    );
}

#[test]
fn text_form_shows_a_deleted_line_with_its_indentation() {
    assert_eq!(
        diagnostic("no `net`", key_deletion()).to_text(),
        concat!(
            "src/main.otk:3:14: error[E0001] unexpected_character: no `net`\n",
            "  fix: delete line 4 `    needs: { net }, // \"net\"`"
        )
    );
}

#[test]
fn a_replacement_of_several_lines_stays_on_one_line_of_the_text_form() {
    let fix = Fix::Replace {
        line: 3,
        replace: String::from("a, b"),
        with: String::from("\n    a,\n    b,\n"),
    };
    let found = diagnostic("too long", Some(fix));
    assert_eq!(
        found.to_text(),
        concat!(
            "src/main.otk:3:14: error[E0001] unexpected_character: too long\n",
            "  fix: on line 3 replace `a, b` with `\\n    a,\\n    b,\\n`"
        )
    );
    assert!(
        found
            .to_json()
            .ends_with(r#""fix":{"line":3,"replace":"a, b","with":"\n    a,\n    b,\n"}}"#),
        "{found:?}"
    );
}
