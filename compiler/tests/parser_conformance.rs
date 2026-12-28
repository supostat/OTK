mod conformance_suite;

use std::path::Path;
use std::process::Command;

use conformance_suite::assert_suite_passes;

#[test]
fn golden_trees_pass() {
    assert_suite_passes(&["tests/golden/parse"]);
}

#[test]
fn trees_of_the_example_programs_pass() {
    assert_suite_passes(&[
        "tests/golden/examples/lexer.tree",
        "tests/golden/examples/parser.tree",
    ]);
}

#[test]
fn syntax_errors_are_reported_at_their_lines() {
    assert_suite_passes(&["tests/compile-fail/syntax"]);
}

#[test]
fn check_accepts_the_example_programs() {
    let output = Command::new(env!("CARGO_BIN_EXE_otk0"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .args(["check", "examples/"])
        .output()
        .expect("otk0 starts");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}
