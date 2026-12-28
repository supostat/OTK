use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::command::Command;
use crate::diagnostic::Diagnostic;
use crate::lexed_source::LexedSource;
use crate::lexer::lex;
use crate::parser::parse;
use crate::source_file::SourceFile;
use crate::source_reader::{read_source, source_paths};
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax_dump::syntax_dump;
use crate::token_dump::token_dump;

const USAGE: &str = "\
usage: otk0 <command> [arguments]
commands:
  lex <file>             print the tokens of a file
  parse <file>           print the syntax tree of a file
  check <path> [--json]  report the errors of a file or of every .otk file below a directory
exit codes: 0 success, 1 errors in the source, 2 usage error";
const DIAGNOSTICS_EXIT_CODE: u8 = 1;
const USAGE_ERROR_EXIT_CODE: u8 = 2;

pub fn run(arguments: &[OsString]) -> ExitCode {
    let outcome = match Command::parse(arguments) {
        Ok(Command::Lex { file }) => run_lex(&file),
        Ok(Command::Parse { file }) => run_parse(&file),
        Ok(Command::Check { path, json }) => run_check(&path, json),
        Err(problem) => Err(problem),
    };
    match outcome {
        Ok(exit_code) => exit_code,
        Err(problem) => {
            print_error(&format!("otk0: {problem}\n{USAGE}\n"));
            ExitCode::from(USAGE_ERROR_EXIT_CODE)
        }
    }
}

fn run_lex(file: &Path) -> Result<ExitCode, String> {
    let bytes = read_source(file)?;
    match lex_bytes(file.display().to_string(), bytes) {
        Ok((source, lexed)) => Ok(print(&token_dump(&source, &lexed), ExitCode::SUCCESS)),
        Err(diagnostics) => Ok(report(&diagnostics, false)),
    }
}

fn lex_bytes(path: String, bytes: Vec<u8>) -> Result<(SourceFile, LexedSource), Vec<Diagnostic>> {
    let source = SourceFile::decode(path, bytes)?;
    let lexed = lex(&source)?;
    Ok((source, lexed))
}

fn run_parse(file: &Path) -> Result<ExitCode, String> {
    let bytes = read_source(file)?;
    match parse_bytes(file.display().to_string(), bytes) {
        Ok((source, tree)) => Ok(print(&syntax_dump(&source, &tree), ExitCode::SUCCESS)),
        Err(diagnostics) => Ok(report(&diagnostics, false)),
    }
}

fn parse_bytes(path: String, bytes: Vec<u8>) -> Result<(SourceFile, SyntaxTree), Vec<Diagnostic>> {
    let (source, lexed) = lex_bytes(path, bytes)?;
    let tree = parse(&source, lexed)?;
    Ok((source, tree))
}

fn run_check(path: &Path, json: bool) -> Result<ExitCode, String> {
    let mut sources = Vec::new();
    for file in source_paths(path)? {
        sources.push((file.display().to_string(), read_source(&file)?));
    }
    let mut diagnostics = Vec::new();
    for (file, bytes) in sources {
        if let Err(found) = parse_bytes(file, bytes) {
            diagnostics.extend(found);
        }
    }
    if diagnostics.is_empty() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(report(&diagnostics, json))
    }
}

fn report(diagnostics: &[Diagnostic], json: bool) -> ExitCode {
    let mut lines = String::new();
    for diagnostic in diagnostics {
        lines.push_str(&if json {
            diagnostic.to_json()
        } else {
            diagnostic.to_text()
        });
        lines.push('\n');
    }
    let exit_code = ExitCode::from(DIAGNOSTICS_EXIT_CODE);
    if json {
        print(&lines, exit_code)
    } else {
        print_error(&lines);
        exit_code
    }
}

fn print(text: &str, exit_code: ExitCode) -> ExitCode {
    match io::stdout().write_all(text.as_bytes()) {
        Ok(()) => exit_code,
        Err(error) => {
            print_error(&format!("otk0: cannot write to standard output: {error}\n"));
            ExitCode::from(USAGE_ERROR_EXIT_CODE)
        }
    }
}

fn print_error(text: &str) {
    let _closed_standard_error = io::stderr().write_all(text.as_bytes());
}
