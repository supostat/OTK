mod file_text;
mod otk0_command;
mod source_directory;
mod usage_error;

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, Permissions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use file_text::text_of;
use otk0_command::{assert_output, run_in, run_otk0};
use source_directory::directory_with;
use usage_error::assert_usage_error;

#[test]
fn no_arguments_is_a_usage_error() {
    assert_usage_error(&run_in(Path::new("."), &[]), "no command given");
}

#[test]
fn unknown_command_is_a_usage_error_that_names_it() {
    let output = run_in(Path::new("."), &["compile", "main.otk"]);
    assert_usage_error(&output, "unknown command `compile`");
}

#[test]
fn command_that_is_not_utf8_is_a_usage_error() {
    let output = run_otk0(Path::new("."), &[OsStr::from_bytes(b"l\xffx")]);
    assert_usage_error(&output, "unknown command `l\u{fffd}x`");
}

#[test]
fn wrong_arguments_are_usage_errors() {
    let directory = directory_with("wrong_arguments", &[("a.otk", "a\n")]);
    let cases: [(&[&str], &str); 13] = [
        (&["lex"], "`lex` needs a path"),
        (&["check", "--json"], "`check` needs a path"),
        (&["lex", "a.otk", "a.otk"], "`lex` takes one path"),
        (&["check", "a.otk", "a.otk"], "`check` takes one path"),
        (&["lex", "a.otk", "--json"], "`lex` has no option `--json`"),
        (&["parse"], "`parse` needs a path"),
        (&["parse", "a.otk", "a.otk"], "`parse` takes one path"),
        (
            &["parse", "a.otk", "--json"],
            "`parse` has no option `--json`",
        ),
        (
            &["check", "a.otk", "--fix"],
            "`check` has no option `--fix`",
        ),
        (&["fmt"], "`fmt` needs a path"),
        (&["fmt", "--check"], "`fmt` needs a path"),
        (&["fmt", "a.otk", "a.otk"], "`fmt` takes one path"),
        (&["fmt", "a.otk", "--json"], "`fmt` has no option `--json`"),
    ];
    for (arguments, problem) in cases {
        assert_usage_error(&run_in(&directory, arguments), problem);
    }
}

#[test]
fn unreadable_paths_are_usage_errors() {
    let directory = directory_with("unreadable_paths", &[("sources/a.otk", "a\n")]);
    let missing = "cannot read `b.otk`: No such file or directory (os error 2)";
    assert_usage_error(&run_in(&directory, &["lex", "b.otk"]), missing);
    assert_usage_error(&run_in(&directory, &["parse", "b.otk"]), missing);
    assert_usage_error(&run_in(&directory, &["check", "b.otk"]), missing);
    assert_usage_error(&run_in(&directory, &["fmt", "b.otk"]), missing);
    assert_usage_error(
        &run_in(&directory, &["lex", "sources"]),
        "cannot read `sources`: Is a directory (os error 21)",
    );
}

#[test]
fn directory_without_sources_is_a_usage_error() {
    let directory = directory_with("no_sources", &[("sources/notes.txt", ";")]);
    assert_usage_error(
        &run_in(&directory, &["check", "sources"]),
        "no .otk files below `sources`",
    );
}

#[test]
fn lex_prints_the_tokens() {
    let directory = directory_with("lex_tokens", &[("a.otk", "a = 1\n")]);
    assert_output(
        &run_in(&directory, &["lex", "a.otk"]),
        0,
        "1:1 Ident a\n1:3 Assign\n1:5 Int 1\n1:6 Newline\n2:1 Eof\n",
        "",
    );
}

#[test]
fn lex_of_a_broken_file_prints_diagnostics_and_no_tokens() {
    let directory = directory_with("lex_errors", &[("a.otk", "a # 1\n")]);
    assert_output(
        &run_in(&directory, &["lex", "a.otk"]),
        1,
        "",
        "a.otk:1:3: error[E0001] unexpected_character: unexpected `#`\n",
    );
}

#[test]
fn parse_prints_the_tree() {
    let directory = directory_with("parse_tree", &[("a.otk", "const A: i64 = 1\n")]);
    assert_output(
        &run_in(&directory, &["parse", "a.otk"]),
        0,
        "(file (const A (type i64) (int 1)))\n",
        "",
    );
}

#[test]
fn parse_of_a_broken_file_prints_diagnostics_and_no_tree() {
    let directory = directory_with("parse_errors", &[("a.otk", "const A = 1\n")]);
    assert_output(
        &run_in(&directory, &["parse", "a.otk"]),
        1,
        "",
        "a.otk:1:9: error[E0101] unexpected_token: expected `:` and a type, found `=`\n",
    );
}

#[test]
fn a_file_with_lexical_errors_is_not_parsed() {
    let directory = directory_with("lexical_errors_first", &[("a.otk", "const A = 1 #\n")]);
    let lexical_error = "a.otk:1:13: error[E0001] unexpected_character: unexpected `#`\n";
    for command in ["parse", "check"] {
        assert_output(
            &run_in(&directory, &[command, "a.otk"]),
            1,
            "",
            lexical_error,
        );
    }
}

#[test]
fn check_reports_syntax_errors() {
    let directory = directory_with("check_syntax", &[("a.otk", "a\n")]);
    assert_output(
        &run_in(&directory, &["check", "a.otk"]),
        1,
        "",
        "a.otk:1:1: error[E0101] unexpected_token: expected a declaration, found `a`\n",
    );
}

#[test]
fn check_of_correct_sources_prints_nothing() {
    let directory = directory_with("check_success", &[("a.otk", "const LIMIT: i64 = 1\n")]);
    assert_output(&run_in(&directory, &["check", "."]), 0, "", "");
    assert_output(&run_in(&directory, &["check", ".", "--json"]), 0, "", "");
}

#[test]
fn check_reports_every_source_below_a_directory_in_sorted_order() {
    let directory = directory_with(
        "check_directory",
        &[
            ("sources/c.otk", "#"),
            ("sources/b/nested.otk", "#"),
            ("sources/a.otk", "a\n#"),
            ("sources/notes.txt", "#"),
        ],
    );
    assert_output(
        &run_in(&directory, &["check", "sources"]),
        1,
        "",
        concat!(
            "sources/a.otk:2:1: error[E0001] unexpected_character: unexpected `#`\n",
            "sources/b/nested.otk:1:1: error[E0001] unexpected_character: unexpected `#`\n",
            "sources/c.otk:1:1: error[E0001] unexpected_character: unexpected `#`\n",
        ),
    );
}

#[test]
fn check_prints_json_lines_to_standard_output() {
    let directory = directory_with("check_json", &[("a.otk", "#\n#\n")]);
    let lines = concat!(
        r#"{"code":"E0001","kind":"unexpected_character","severity":"error","#,
        r#""file":"a.otk","line":1,"col":1,"message":"unexpected `#`"}"#,
        "\n",
        r#"{"code":"E0001","kind":"unexpected_character","severity":"error","#,
        r#""file":"a.otk","line":2,"col":1,"message":"unexpected `#`"}"#,
        "\n",
    );
    for arguments in [["check", "a.otk", "--json"], ["check", "--json", "a.otk"]] {
        assert_output(&run_in(&directory, &arguments), 1, lines, "");
    }
}

#[test]
fn check_offers_to_turn_misplaced_documentation_into_a_comment() {
    let directory = directory_with(
        "documentation_fix",
        &[("a.otk", "fn f() {\n    /// Text.\n}\n")],
    );
    let line = concat!(
        r#"{"code":"E0110","kind":"misplaced_documentation","severity":"error","#,
        r#""file":"a.otk","line":2,"col":5,"message":"misplaced documentation comment: "#,
        r#"it stands on its own line before a declaration, a struct field or an enum variant","#,
        r#""fix":{"line":2,"replace":"///","with":"//"}}"#,
        "\n",
    );
    assert_output(
        &run_in(&directory, &["check", "a.otk", "--json"]),
        1,
        line,
        "",
    );
}

#[test]
fn check_offers_to_write_a_compound_assignment_as_a_plain_one() {
    let text = "fn f() {\n    x += 1\n}\n\nfn g() {\n    x *= a + b\n}\n";
    let directory = directory_with("compound_assignment_fix", &[("a.otk", text)]);
    let lines = concat!(
        r#"{"code":"E0112","kind":"compound_assignment","severity":"error","file":"a.otk","#,
        r#""line":2,"col":7,"message":"there is no `+=`: OTK has plain assignment only","#,
        r#""fix":{"line":2,"replace":"x += 1","with":"x = x + 1"}}"#,
        "\n",
        r#"{"code":"E0112","kind":"compound_assignment","severity":"error","file":"a.otk","#,
        r#""line":6,"col":7,"message":"there is no `*=`: OTK has plain assignment only","#,
        r#""fix":{"line":6,"replace":"x *= a + b","with":"x = x * (a + b)"}}"#,
        "\n",
    );
    assert_output(
        &run_in(&directory, &["check", "a.otk", "--json"]),
        1,
        lines,
        "",
    );
}

#[test]
fn the_fixes_of_every_compound_assignment_repair_a_function_after_one_check() {
    let mut text = String::from(
        "\
pub fn f(mut total: i64, v: Vec<i64>) {
    total += 1          // reported: E0112
    total -= v[0] - 2   // lost
    total *= 3          // lost
}
",
    );
    let fixes = [
        (2, "+=", "total += 1", "total = total + 1"),
        (3, "-=", "total -= v[0] - 2", "total = total - (v[0] - 2)"),
        (4, "*=", "total *= 3", "total = total * 3"),
    ];
    let directory = directory_with("several_compound_assignments", &[("a.otk", &text)]);
    let mut lines = String::new();
    for (line, operator, compound, plain) in fixes {
        lines.push_str(&format!(
            concat!(
                r#"{{"code":"E0112","kind":"compound_assignment","severity":"error","file":"a.otk","#,
                r#""line":{},"col":11,"message":"there is no `{}`: OTK has plain assignment only","#,
                r#""fix":{{"line":{},"replace":"{}","with":"{}"}}}}"#,
                "\n",
            ),
            line, operator, line, compound, plain
        ));
        text = text.replace(compound, plain);
    }
    assert_output(
        &run_in(&directory, &["check", "a.otk", "--json"]),
        1,
        &lines,
        "",
    );
    let directory = directory_with("several_plain_assignments", &[("a.otk", &text)]);
    assert_output(&run_in(&directory, &["check", "a.otk"]), 0, "", "");
}

#[test]
fn the_fixes_of_arguments_without_names_repair_the_file() {
    let mut text = String::from(
        "\
pub fn skip(source: Str, mut place: i64, step: i64) {
    if place < source.len() {
        place = place + step
    }
}

pub fn skip_two(source: Str) -> i64 {
    var start = 0
    skip(source, mut start, 1 + 1)
    return start
}
",
    );
    let fixes = [
        (18, "place", "mut start", "place: mut start"),
        (29, "step", "1 + 1", "step: 1 + 1"),
    ];
    let directory = directory_with("arguments_without_names", &[("a.otk", &text)]);
    let mut lines = String::new();
    for (column, name, written, named) in fixes {
        lines.push_str(&format!(
            concat!(
                r#"{{"code":"E0705","kind":"wrong_argument_name","severity":"error","file":"a.otk","#,
                r#""line":9,"col":{},"message":"this argument needs its name, `{}: ...`, "#,
                r#"because `skip` has 3 parameters","#,
                r#""fix":{{"line":9,"replace":"{}","with":"{}"}}}}"#,
                "\n",
            ),
            column, name, written, named
        ));
        text = text.replace(written, named);
    }
    assert_output(
        &run_in(&directory, &["check", "a.otk", "--json"]),
        1,
        &lines,
        "",
    );
    let directory = directory_with("arguments_with_names", &[("a.otk", &text)]);
    assert_output(&run_in(&directory, &["check", "a.otk"]), 0, "", "");
}

#[test]
fn the_fix_of_an_argument_whose_text_stands_twice_on_its_line_holds_what_follows_it() {
    let text = "\
pub fn volume(width: i64, height: i64, depth: i64) -> i64 {
    return width * height * depth
}

pub fn volume_of_a_cube(size: i64) -> i64 {
    return volume(size, size, depth: size)
}
";
    let directory = directory_with("argument_text_twice", &[("a.otk", text)]);
    let line = concat!(
        r#"{"code":"E0705","kind":"wrong_argument_name","severity":"error","file":"a.otk","#,
        r#""line":6,"col":25,"message":"this argument needs its name, `height: ...`, "#,
        r#"because `volume` has 3 parameters","#,
        r#""fix":{"line":6,"replace":" size,","with":" height: size,"}}"#,
        "\n",
    );
    assert_output(
        &run_in(&directory, &["check", "a.otk", "--json"]),
        1,
        line,
        "",
    );
}

#[test]
fn a_file_whose_errors_are_all_recoverable_has_no_tree_and_is_not_formatted() {
    let text = "fn  f( ) {\n  /// Text.\n  x  +=  1\n}\n";
    let directory = directory_with("recoverable_errors", &[("a.otk", text)]);
    let lines = concat!(
        "a.otk:2:3: error[E0110] misplaced_documentation: misplaced documentation comment: ",
        "it stands on its own line before a declaration, a struct field or an enum variant\n",
        "  fix: on line 2 replace `///` with `//`\n",
        "a.otk:3:6: error[E0112] compound_assignment: there is no `+=`: ",
        "OTK has plain assignment only\n",
        "  fix: on line 3 replace `x  +=  1` with `x = x + 1`\n",
    );
    for arguments in [
        vec!["parse", "a.otk"],
        vec!["fmt", "a.otk"],
        vec!["fmt", "a.otk", "--check"],
    ] {
        assert_output(&run_in(&directory, &arguments), 1, "", lines);
        assert_eq!(text_of(&directory, "a.otk"), text);
    }
}

#[test]
fn the_fix_of_misplaced_documentation_replaces_only_its_own_slashes() {
    let cases = [
        ("/// Text. ///", "/// ", "// "),
        ("/// See //// above.", " /// ", " // "),
    ];
    for (comment, replace, with) in cases {
        let text = format!("fn f() {{\n    {comment}\n}}\n");
        let directory = directory_with("documentation_with_slashes", &[("a.otk", &text)]);
        let output = run_in(&directory, &["check", "a.otk", "--json"]);
        let lines = String::from_utf8_lossy(&output.stdout);
        let fix = format!(r#""fix":{{"line":2,"replace":"{replace}","with":"{with}"}}}}"#);
        assert_eq!(lines.lines().count(), 1, "{lines}");
        assert!(lines.starts_with(r#"{"code":"E0110","#), "{lines}");
        assert!(lines.trim_end().ends_with(&fix), "{lines}");
    }
}

#[test]
fn fmt_rewrites_the_sources_below_a_directory() {
    let directory = directory_with(
        "fmt_directory",
        &[
            ("sources/a.otk", "fn  f( ) { }"),
            ("sources/nested/b.otk", "const A:i64=1"),
            ("sources/notes.txt", "fn  f( ) { }"),
        ],
    );
    assert_output(&run_in(&directory, &["fmt", "sources"]), 0, "", "");
    assert_eq!(text_of(&directory, "sources/a.otk"), "fn f() {}\n");
    assert_eq!(
        text_of(&directory, "sources/nested/b.otk"),
        "const A: i64 = 1\n"
    );
    assert_eq!(text_of(&directory, "sources/notes.txt"), "fn  f( ) { }");
}

#[test]
fn fmt_does_not_write_a_canonical_file() {
    let directory = directory_with("fmt_canonical", &[("a.otk", "fn f() {}\n")]);
    let file = directory.join("a.otk");
    let long_ago = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let opened = File::options().write(true).open(&file).expect("the file");
    opened.set_modified(long_ago).expect("the time is settable");
    drop(opened);
    assert_output(&run_in(&directory, &["fmt", "a.otk"]), 0, "", "");
    let modified = fs::metadata(&file).and_then(|metadata| metadata.modified());
    assert_eq!(modified.expect("the time of the file"), long_ago);
}

#[test]
fn fmt_check_names_the_first_line_that_differs_and_writes_nothing() {
    let files = [
        ("canonical.otk", "fn f() {}\n"),
        ("first_line.otk", "\nfn f() {}\n"),
        ("line_end.otk", "fn f() {}\n\nfn g() {}"),
        ("extra_line.otk", "fn f() {}\n\n"),
        ("third_line.otk", "fn f() {\n    a()\n  b()\n}\n"),
    ];
    let directory = directory_with("fmt_check", &files);
    let listed = "./extra_line.otk:2\n./first_line.otk:1\n./line_end.otk:3\n./third_line.otk:3\n";
    for arguments in [["fmt", ".", "--check"], ["fmt", "--check", "."]] {
        assert_output(&run_in(&directory, &arguments), 1, listed, "");
    }
    for (file, text) in files {
        assert_eq!(text_of(&directory, file), text);
    }
    assert_output(
        &run_in(&directory, &["fmt", "canonical.otk", "--check"]),
        0,
        "",
        "",
    );
}

#[test]
fn fmt_formats_the_correct_files_beside_a_broken_one() {
    let files = [
        ("a.otk", "fn  a( ) { }"),
        ("b.otk", "fn  b( ) { # }"),
        ("c.otk", "fn  c( ) { }"),
    ];
    let directory = directory_with("fmt_beside_broken", &files);
    let problem = "./b.otk:1:12: error[E0001] unexpected_character: unexpected `#`\n";
    assert_output(
        &run_in(&directory, &["fmt", ".", "--check"]),
        1,
        "./a.otk:1\n./c.otk:1\n",
        problem,
    );
    assert_output(&run_in(&directory, &["fmt", "."]), 1, "", problem);
    assert_eq!(text_of(&directory, "a.otk"), "fn a() {}\n");
    assert_eq!(text_of(&directory, "b.otk"), "fn  b( ) { # }");
    assert_eq!(text_of(&directory, "c.otk"), "fn c() {}\n");
}

#[test]
fn a_file_that_cannot_be_written_is_a_usage_error() {
    let directory = directory_with("fmt_read_only", &[("a.otk", "fn  f( ) { }")]);
    let file = directory.join("a.otk");
    fs::set_permissions(&file, Permissions::from_mode(0o444)).expect("the mode is settable");
    if OpenOptions::new().write(true).open(&file).is_ok() {
        eprintln!("skipped: this user may write a read-only file");
        return;
    }
    assert_usage_error(
        &run_in(&directory, &["fmt", "a.otk"]),
        "cannot write `a.otk`: Permission denied (os error 13)",
    );
}
