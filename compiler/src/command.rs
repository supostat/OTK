use std::ffi::OsString;
use std::path::PathBuf;

use crate::command_arguments::CommandArguments;

const CHECK_OPTION: &str = "--check";
const JSON_OPTION: &str = "--json";

pub enum Command {
    Lex {
        file: PathBuf,
        root: Option<PathBuf>,
    },
    Parse {
        file: PathBuf,
        root: Option<PathBuf>,
    },
    Format {
        path: PathBuf,
        root: Option<PathBuf>,
        check: bool,
    },
    Check {
        path: PathBuf,
        root: Option<PathBuf>,
        json: bool,
    },
}

impl Command {
    pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
        let Some((name, rest)) = arguments.split_first() else {
            return Err(String::from("no command given"));
        };
        match name.to_str() {
            Some("lex") => {
                let given = CommandArguments::parse("lex", rest, None)?;
                Ok(Command::Lex {
                    file: given.path,
                    root: given.root,
                })
            }
            Some("parse") => {
                let given = CommandArguments::parse("parse", rest, None)?;
                Ok(Command::Parse {
                    file: given.path,
                    root: given.root,
                })
            }
            Some("fmt") => {
                let given = CommandArguments::parse("fmt", rest, Some(CHECK_OPTION))?;
                Ok(Command::Format {
                    path: given.path,
                    root: given.root,
                    check: given.has_own_option,
                })
            }
            Some("check") => {
                let given = CommandArguments::parse("check", rest, Some(JSON_OPTION))?;
                Ok(Command::Check {
                    path: given.path,
                    root: given.root,
                    json: given.has_own_option,
                })
            }
            _ => Err(format!("unknown command `{}`", name.to_string_lossy())),
        }
    }
}
