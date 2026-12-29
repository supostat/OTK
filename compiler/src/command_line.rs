use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::command::Command;
use crate::diagnostic::Diagnostic;
use crate::formatter::formatted_text;
use crate::lexed_source::LexedSource;
use crate::lexer::lex;
use crate::modules::module_check::check_modules;
use crate::modules::module_loader::load_modules;
use crate::modules::module_root::path_below_root;
use crate::parsed_source::ParsedSource;
use crate::source_file::SourceFile;
use crate::source_reader::{read_source, source_paths};
use crate::source_writer::write_source;
use crate::syntax_dump::syntax_dump;
use crate::token_dump::token_dump;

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
const DIAGNOSTICS_EXIT_CODE: u8 = 1;
const USAGE_ERROR_EXIT_CODE: u8 = 2;

pub fn run(arguments: &[OsString]) -> ExitCode {
    let outcome = match Command::parse(arguments) {
        Ok(Command::Lex { file, root }) => run_lex(&file, root.as_deref()),
        Ok(Command::Parse { file, root }) => run_parse(&file, root.as_deref()),
        Ok(Command::Format { path, root, check }) => run_format(&path, root.as_deref(), check),
        Ok(Command::Check { path, root, json }) => run_check(&path, root.as_deref(), json),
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

fn require_file_below_root(file: &Path, root: Option<&Path>) -> Result<(), String> {
    if let Some(root) = root {
        path_below_root(file, root)?;
    }
    Ok(())
}

fn run_lex(file: &Path, root: Option<&Path>) -> Result<ExitCode, String> {
    require_file_below_root(file, root)?;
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

fn run_parse(file: &Path, root: Option<&Path>) -> Result<ExitCode, String> {
    require_file_below_root(file, root)?;
    let bytes = read_source(file)?;
    match ParsedSource::parse(file.display().to_string(), bytes) {
        Ok(parsed) => {
            let dump = syntax_dump(&parsed.source, &parsed.tree);
            Ok(print(&dump, ExitCode::SUCCESS))
        }
        Err(diagnostics) => Ok(report(&diagnostics, false)),
    }
}

fn run_format(path: &Path, root: Option<&Path>, check: bool) -> Result<ExitCode, String> {
    require_file_below_root(path, root)?;
    let mut diagnostics = Vec::new();
    let mut differences = String::new();
    for (file, bytes) in read_sources(path)? {
        match ParsedSource::parse(file.display().to_string(), bytes) {
            Ok(parsed) => {
                let source = &parsed.source;
                let formatted = formatted_text(source, &parsed.tree);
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

fn run_check(path: &Path, root: Option<&Path>, json: bool) -> Result<ExitCode, String> {
    let diagnostics = check_modules(&load_modules(path, root)?);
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
