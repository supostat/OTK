use std::process::Output;

use crate::otk0_command::assert_output;

const USAGE: &str = "\
usage: otk0 <command> [arguments]
commands:
  lex <file>             print the tokens of a file
  parse <file>           print the syntax tree of a file
  fmt <path> [--check]   rewrite the files in the canonical layout, or only list those not in it
  check <path> [--json]  report the errors of a file and of the modules it imports,
                         or of every .otk file below a directory
options:
  --root <dir>           the module root of the given file, by default its directory
exit codes: 0 success, 1 errors in the source, 2 usage error";

#[track_caller]
pub fn assert_usage_error(output: &Output, problem: &str) {
    assert_output(output, 2, "", &format!("otk0: {problem}\n{USAGE}\n"));
}
