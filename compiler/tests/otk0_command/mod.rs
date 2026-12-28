use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};

pub fn run_otk0(directory: &Path, arguments: &[&OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_otk0"))
        .current_dir(directory)
        .args(arguments)
        .output()
        .expect("otk0 starts")
}

pub fn run_in(directory: &Path, arguments: &[&str]) -> Output {
    let mut raw_arguments = Vec::new();
    for argument in arguments {
        raw_arguments.push(OsStr::new(*argument));
    }
    run_otk0(directory, &raw_arguments)
}

#[track_caller]
pub fn assert_output(output: &Output, exit_code: i32, stdout: &str, stderr: &str) {
    assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
    assert_eq!(String::from_utf8_lossy(&output.stderr), stderr);
    assert_eq!(output.status.code(), Some(exit_code));
}
