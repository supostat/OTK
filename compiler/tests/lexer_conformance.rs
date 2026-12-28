mod conformance_suite;

use conformance_suite::assert_suite_passes;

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
