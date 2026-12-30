use std::path::Path;

use crate::otk0_command::{assert_output, run_in};

#[track_caller]
pub fn assert_reported(directory: &Path, main_file: &str, diagnostics: &[&str]) {
    let exit_code = if diagnostics.is_empty() { 0 } else { 1 };
    for arguments in [
        vec!["check", "src", "--json"],
        vec!["check", main_file, "--root", "src", "--json"],
    ] {
        let output = run_in(directory, &arguments);
        assert_output(&output, exit_code, &diagnostics.concat(), "");
    }
}
