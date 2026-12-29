use crate::otk0_command::{assert_output, run_in};
use crate::source_directory::directory_with;

#[track_caller]
pub fn assert_check_of(name: &str, files: &[(&str, &str)], expected: &str) {
    let directory = directory_with(name, files);
    let exit_code = if expected.is_empty() { 0 } else { 1 };
    let output = run_in(&directory, &["check", "main.otk"]);
    assert_output(&output, exit_code, "", expected);
}

#[track_caller]
pub fn assert_check(name: &str, text: &str, expected: &str) {
    assert_check_of(name, &[("main.otk", text)], expected);
}
