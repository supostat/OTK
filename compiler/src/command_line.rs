use std::ffi::OsString;
use std::process::ExitCode;

const USAGE: &str = "usage: otk0 <command> [arguments]";
const USAGE_ERROR_EXIT_CODE: u8 = 2;

pub fn run(arguments: &[OsString]) -> ExitCode {
    let problem = match arguments.first() {
        Some(command) => format!("unknown command `{}`", command.to_string_lossy()),
        None => String::from("no command given"),
    };
    eprintln!("otk0: {problem}");
    eprintln!("{USAGE}");
    ExitCode::from(USAGE_ERROR_EXIT_CODE)
}
