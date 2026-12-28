use std::path::Path;
use std::process::Command;

fn assert_suite_passes(paths: &[&str]) {
    let output = Command::new("sh")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .arg("tests/conformance.sh")
        .arg(env!("CARGO_BIN_EXE_otk0"))
        .args(paths)
        .output()
        .expect("the conformance runner starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn golden_token_dumps_pass() {
    assert_suite_passes(&["tests/golden/lex"]);
}

#[test]
fn token_dumps_of_the_example_programs_pass() {
    assert_suite_passes(&[
        "tests/golden/examples/lexer.tokens",
        "tests/golden/examples/parser.tokens",
    ]);
}

#[test]
fn lexical_errors_are_reported_at_their_lines() {
    assert_suite_passes(&["tests/compile-fail/lexical"]);
}
