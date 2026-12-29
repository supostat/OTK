mod conformance_suite;
mod otk0_command;
mod source_directory;
mod usage_error;

use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};

use conformance_suite::assert_suite_passes;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;
use usage_error::assert_usage_error;

fn module_calling(imports: &[&str]) -> String {
    let mut lines = String::new();
    let mut calls = String::new();
    for import in imports {
        let (_, name) = import.rsplit_once('.').unwrap_or(("", import));
        lines.push_str(&format!("import {import}\n"));
        calls.push_str(&format!("    {name}.f()\n"));
    }
    format!("{lines}\npub fn f() {{\n{calls}}}\n")
}

#[test]
fn import_errors_are_reported_once_in_their_file() {
    assert_suite_passes(&["tests/compile-fail/modules"]);
}

#[test]
fn right_imports_check_clean() {
    assert_suite_passes(&["tests/check-pass/modules"]);
}

#[test]
fn a_cycle_is_one_json_line_with_the_way_through_its_modules() {
    let directory = directory_with(
        "cycle_as_json",
        &[
            ("main.otk", &module_calling(&["shapes.circle"])),
            ("shapes/circle.otk", &module_calling(&["shapes.point"])),
            ("shapes/point.otk", &module_calling(&["shapes.circle"])),
        ],
    );
    let line = concat!(
        r#"{"code":"E0203","kind":"import_cycle","severity":"error","#,
        r#""file":"./shapes/circle.otk","line":1,"col":8,"message":"modules import each other: "#,
        r#"`shapes.circle -> shapes.point -> shapes.circle`"}"#,
        "\n",
    );
    assert_output(&run_in(&directory, &["check", ".", "--json"]), 1, line, "");
}

#[test]
fn cycles_with_different_first_files_are_reported_each_in_its_own() {
    let directory = directory_with(
        "several_cycles",
        &[
            ("a.otk", &module_calling(&["hub"])),
            ("b.otk", &module_calling(&["a", "hub"])),
            ("c.otk", &module_calling(&["d"])),
            ("d.otk", &module_calling(&["c"])),
            ("hub.otk", &module_calling(&["a", "b"])),
        ],
    );
    let lines = concat!(
        "./a.otk:1:8: error[E0203] import_cycle: modules import each other: `a -> hub -> a`\n",
        "./b.otk:2:8: error[E0203] import_cycle: modules import each other: `b -> hub -> b`\n",
        "./c.otk:1:8: error[E0203] import_cycle: modules import each other: `c -> d -> c`\n",
    );
    assert_output(&run_in(&directory, &["check", "."]), 1, "", lines);
}

#[test]
fn the_shortest_of_several_cycles_is_shown() {
    let directory = directory_with(
        "shortest_cycle",
        &[
            ("a.otk", &module_calling(&["b", "c", "d"])),
            ("b.otk", &module_calling(&["e"])),
            ("c.otk", &module_calling(&["a"])),
            ("d.otk", &module_calling(&["e"])),
            ("e.otk", &module_calling(&["a"])),
        ],
    );
    let line = "./a.otk:2:8: error[E0203] import_cycle: modules import each other: `a -> c -> a`\n";
    assert_output(&run_in(&directory, &["check", "."]), 1, "", line);
}

#[test]
fn a_type_import_closes_a_cycle() {
    let directory = directory_with(
        "cycle_of_types",
        &[
            (
                "a.otk",
                "import b.Right\n\npub struct Left {\n    right: Right,\n}\n",
            ),
            (
                "b.otk",
                "import a.Left\n\npub enum Right {\n    Of(Vec<Left>),\n}\n",
            ),
        ],
    );
    let line = "./a.otk:1:8: error[E0203] import_cycle: modules import each other: `a -> b -> a`\n";
    assert_output(&run_in(&directory, &["check", "."]), 1, "", line);
}

#[test]
fn nothing_is_said_about_names_from_a_module_that_does_not_parse() {
    let directory = directory_with(
        "module_that_does_not_parse",
        &[
            (
                "main.otk",
                "import broken\nimport broken.Token\nimport broken.tokenize\n",
            ),
            ("broken.otk", "import main\nimport absent\n\nstruct\n"),
        ],
    );
    let line = "./broken.otk:4:7: error[E0101] unexpected_token: expected a struct name, found the end of the line\n";
    assert_output(&run_in(&directory, &["check", "."]), 1, "", line);
}

#[test]
fn diagnostics_are_sorted_by_file_and_line() {
    let directory = directory_with(
        "sorted_diagnostics",
        &[
            (
                "b.otk",
                "import absent\nimport c\nimport c.LIMIT\n\npub fn f() {}\n",
            ),
            ("b/nested.otk", "import absent\n"),
            (
                "c.otk",
                "import b\n\npub const LIMIT: i64 = 1\n\npub fn f() {\n    b.f()\n}\n",
            ),
            ("a.otk", "#"),
        ],
    );
    let lines = concat!(
        "./a.otk:1:1: error[E0001] unexpected_character: unexpected `#`\n",
        "./b/nested.otk:1:8: error[E0201] unknown_module: there is no module `absent`: no file `./absent.otk`\n",
        "./b.otk:1:8: error[E0201] unknown_module: there is no module `absent`: no file `./absent.otk`\n",
        "./b.otk:2:8: error[E0203] import_cycle: modules import each other: `b -> c -> b`\n",
        "./b.otk:3:10: error[E0202] unknown_imported_type: `LIMIT` is a constant, and only types are imported by name: ",
        "write `import c` and use `c.LIMIT`\n",
    );
    assert_output(&run_in(&directory, &["check", "."]), 1, "", lines);
}

#[test]
fn check_of_a_file_covers_the_modules_it_reaches_and_no_others() {
    let directory = directory_with(
        "reached_modules",
        &[
            ("main.otk", &module_calling(&["first"])),
            ("first.otk", &module_calling(&["nested.second"])),
            ("nested.otk", "import absent\n"),
            ("nested/second.otk", &module_calling(&["absent"])),
            ("unreached.otk", "import absent\n"),
        ],
    );
    let problem = "error[E0201] unknown_module: there is no module `absent`: no file";
    assert_output(
        &run_in(&directory, &["check", "main.otk"]),
        1,
        "",
        &format!("nested/second.otk:1:8: {problem} `absent.otk`\n"),
    );
    assert_output(
        &run_in(&directory, &["check", "./main.otk"]),
        1,
        "",
        &format!("./nested/second.otk:1:8: {problem} `./absent.otk`\n"),
    );
}

#[test]
fn a_function_import_leads_to_the_module_of_the_function() {
    let directory = directory_with(
        "function_import",
        &[
            ("main.otk", "import parse.lexer.tokenize\n"),
            ("parse/lexer.otk", "import absent\n\npub fn tokenize() {}\n"),
        ],
    );
    let lines = concat!(
        "main.otk:1:20: error[E0202] unknown_imported_type: `tokenize` is a function, ",
        "and only types are imported by name: write `import parse.lexer` and call `lexer.tokenize(...)`\n",
        "parse/lexer.otk:1:8: error[E0201] unknown_module: ",
        "there is no module `absent`: no file `absent.otk`\n",
    );
    assert_output(&run_in(&directory, &["check", "main.otk"]), 1, "", lines);
}

#[test]
fn a_file_is_no_module_under_a_name_with_other_letter_case() {
    let directory = directory_with(
        "letter_case_of_modules",
        &[
            ("main.otk", "import lexer\nimport parse.tree\n"),
            ("Lexer.otk", "pub fn f() {}\n"),
            ("Parse/tree.otk", "pub fn f() {}\n"),
        ],
    );
    let lines = concat!(
        "main.otk:1:8: error[E0201] unknown_module: there is no module `lexer`: no file `lexer.otk`\n",
        "main.otk:2:8: error[E0201] unknown_module: ",
        "there is no module `parse.tree`: no file `parse/tree.otk`\n",
    );
    assert_output(&run_in(&directory, &["check", "main.otk"]), 1, "", lines);
}

#[test]
fn a_file_given_with_other_letter_case_is_the_module_on_disk() {
    let directory = directory_with(
        "letter_case_of_the_given_file",
        &[
            ("main.otk", &module_calling(&["other"])),
            ("other.otk", &module_calling(&["main"])),
        ],
    );
    if !directory.join("MAIN.otk").exists() {
        eprintln!("skipped: this file system tells letter case apart");
        return;
    }
    let line = "MAIN.otk:1:8: error[E0203] import_cycle: modules import each other: `main -> other -> main`\n";
    assert_output(&run_in(&directory, &["check", "MAIN.otk"]), 1, "", line);
}

#[test]
fn a_linked_file_is_a_module_and_a_linked_directory_is_not_searched() {
    let directory = directory_with(
        "linked_modules",
        &[
            (
                "sources/main.otk",
                "import linked_file\nimport linked.token\n",
            ),
            ("elsewhere/token.otk", "pub fn f() {}\n"),
        ],
    );
    let linked_file = directory.join("sources/linked_file.otk");
    symlink("../elsewhere/token.otk", linked_file).expect("the file is linkable");
    symlink("../elsewhere", directory.join("sources/linked")).expect("the directory is linkable");
    let line = concat!(
        "sources/main.otk:2:8: error[E0201] unknown_module: ",
        "there is no module `linked.token`: no file `sources/linked/token.otk`\n",
    );
    for path in ["sources", "sources/main.otk"] {
        assert_output(&run_in(&directory, &["check", path]), 1, "", line);
    }
}

#[test]
fn an_imported_file_that_cannot_be_read_is_a_usage_error() {
    let directory = directory_with(
        "unreadable_module",
        &[("main.otk", "import secret\n"), ("secret.otk", "")],
    );
    let file = directory.join("secret.otk");
    fs::set_permissions(&file, Permissions::from_mode(0o000)).expect("the mode is settable");
    if fs::read(&file).is_ok() {
        eprintln!("skipped: this user may read every file");
        return;
    }
    assert_usage_error(
        &run_in(&directory, &["check", "main.otk"]),
        "cannot read `secret.otk`: Permission denied (os error 13)",
    );
}

#[test]
fn an_imported_file_that_is_no_text_is_reported_in_that_file() {
    let directory = directory_with("module_that_is_no_text", &[("main.otk", "import bytes\n")]);
    fs::write(directory.join("bytes.otk"), b"\xff").expect("the file is writable");
    let line = "bytes.otk:1:1: error[E0008] invalid_utf8: byte 0xFF is not valid UTF-8; the file is not checked further\n";
    assert_output(&run_in(&directory, &["check", "main.otk"]), 1, "", line);
}
