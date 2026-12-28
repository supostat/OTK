use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::command::Command;
use crate::diagnostic::Diagnostic;
use crate::formatter::formatted_text;
use crate::lexed_source::LexedSource;
use crate::lexer::lex;
use crate::parser::parse;
use crate::source_file::SourceFile;
use crate::source_reader::{read_source, source_paths};
use crate::source_writer::write_source;
use crate::syntax::syntax_tree::SyntaxTree;
use crate::syntax_dump::syntax_dump;
use crate::token_dump::token_dump;

const USAGE: &str = "\
usage: otk0 <command> [arguments]
commands:
  lex <file>             print the tokens of a file
  parse <file>           print the syntax tree of a file
  fmt <path> [--check]   rewrite the files in the canonical layout, or only list those not in it
  check <path> [--json]  report the errors of a file or of every .otk file below a directory
exit codes: 0 success, 1 errors in the source, 2 usage error";
const DIAGNOSTICS_EXIT_CODE: u8 = 1;
const USAGE_ERROR_EXIT_CODE: u8 = 2;

pub fn run(arguments: &[OsString]) -> ExitCode {
    let outcome = match Command::parse(arguments) {
        Ok(Command::Lex { file }) => run_lex(&file),
        Ok(Command::Parse { file }) => run_parse(&file),
        Ok(Command::Format { path, check }) => run_format(&path, check),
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

fn run_format(path: &Path, check: bool) -> Result<ExitCode, String> {
    let mut diagnostics = Vec::new();
    let mut differences = String::new();
    for (file, bytes) in read_sources(path)? {
        match parse_bytes(file.display().to_string(), bytes) {
            Ok((source, tree)) => {
                let formatted = formatted_text(&source, &tree);
                if formatted == source.text {
                    continue;
                }
                if check {
                    let line = first_differing_line(&source.text, &formatted);
                    differences.push_str(&format!("{}:{line}\n", source.path));
                } else {
                    write_source(&file, &formatted)?;
                }
            }
            Err(found) => diagnostics.extend(found),
        }
    }
    let exit_code = if diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        report(&diagnostics, false)
    };
    if differences.is_empty() {
        Ok(exit_code)
    } else {
        Ok(print(&differences, ExitCode::from(DIAGNOSTICS_EXIT_CODE)))
    }
}

fn first_differing_line(source: &str, formatted: &str) -> usize {
    let mut formatted_lines = formatted.split_inclusive('\n');
    let mut line = 1;
    for source_line in source.split_inclusive('\n') {
        if formatted_lines.next() != Some(source_line) {
            break;
        }
        line += 1;
    }
    line
}

fn read_sources(path: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut sources = Vec::new();
    for file in source_paths(path)? {
        let bytes = read_source(&file)?;
        sources.push((file, bytes));
    }
    Ok(sources)
}

fn run_check(path: &Path, json: bool) -> Result<ExitCode, String> {
    let mut diagnostics = Vec::new();
    for (file, bytes) in read_sources(path)? {
        if let Err(found) = parse_bytes(file.display().to_string(), bytes) {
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
