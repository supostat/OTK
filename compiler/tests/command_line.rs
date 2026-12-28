use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const USAGE: &str = "\
usage: otk0 <command> [arguments]
commands:
  lex <file>             print the tokens of a file
  parse <file>           print the syntax tree of a file
  check <path> [--json]  report the errors of a file or of every .otk file below a directory
exit codes: 0 success, 1 errors in the source, 2 usage error";

fn run_otk0(directory: &Path, arguments: &[&OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_otk0"))
        .current_dir(directory)
        .args(arguments)
        .output()
        .expect("otk0 starts")
}

fn run_in(directory: &Path, arguments: &[&str]) -> Output {
    let mut raw_arguments = Vec::new();
    for argument in arguments {
        raw_arguments.push(OsStr::new(*argument));
    }
    run_otk0(directory, &raw_arguments)
}

fn directory_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old directory is removable");
    }
    for (file, text) in files {
        let path = directory.join(file);
        let parent = path.parent().expect("a file has a parent directory");
        fs::create_dir_all(parent).expect("the directory is creatable");
        fs::write(path, text).expect("the file is writable");
    }
    directory
}

fn assert_output(output: &Output, exit_code: i32, stdout: &str, stderr: &str) {
    assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
    assert_eq!(String::from_utf8_lossy(&output.stderr), stderr);
    assert_eq!(output.status.code(), Some(exit_code));
}

fn assert_usage_error(output: &Output, problem: &str) {
    assert_output(output, 2, "", &format!("otk0: {problem}\n{USAGE}\n"));
}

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
    let cases: [(&[&str], &str); 9] = [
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
    let directory = directory_with("check_success", &[("a.otk", "const A: i64 = 1\n")]);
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
