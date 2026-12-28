use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command, Output};

const USAGE: &str = "usage: otk0 <command> [arguments]";

fn run_otk0(arguments: &[&OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_otk0"))
        .args(arguments)
        .output()
        .expect("otk0 starts")
}

fn assert_usage_error(output: &Output, problem: &str) {
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("otk0: {problem}\n{USAGE}\n")
    );
}

#[test]
fn no_arguments_is_a_usage_error() {
    assert_usage_error(&run_otk0(&[]), "no command given");
}

#[test]
fn unknown_command_is_a_usage_error_that_names_it() {
    let output = run_otk0(&[OsStr::new("compile"), OsStr::new("main.otk")]);
    assert_usage_error(&output, "unknown command `compile`");
}

#[test]
fn command_that_is_not_utf8_is_a_usage_error() {
    let output = run_otk0(&[OsStr::from_bytes(b"l\xffx")]);
    assert_usage_error(&output, "unknown command `l\u{fffd}x`");
}
