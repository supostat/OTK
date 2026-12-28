use std::ffi::OsString;
use std::path::PathBuf;

const CHECK_OPTION: &str = "--check";
const JSON_OPTION: &str = "--json";

pub enum Command {
    Lex { file: PathBuf },
    Parse { file: PathBuf },
    Format { path: PathBuf, check: bool },
    Check { path: PathBuf, json: bool },
}

impl Command {
    pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
        let Some((name, rest)) = arguments.split_first() else {
            return Err(String::from("no command given"));
        };
        match name.to_str() {
            Some("lex") => {
                let file = single_path("lex", rest)?;
                Ok(Command::Lex { file })
            }
            Some("parse") => {
                let file = single_path("parse", rest)?;
                Ok(Command::Parse { file })
            }
            Some("fmt") => {
                let (path, check) = path_and_option("fmt", rest, CHECK_OPTION)?;
                Ok(Command::Format { path, check })
            }
            Some("check") => {
                let (path, json) = path_and_option("check", rest, JSON_OPTION)?;
                Ok(Command::Check { path, json })
            }
            _ => Err(format!("unknown command `{}`", name.to_string_lossy())),
        }
    }
}

fn path_and_option(
    command: &str,
    arguments: &[OsString],
    option: &str,
) -> Result<(PathBuf, bool), String> {
    let mut paths = arguments.to_vec();
    paths.retain(|argument| argument != option);
    let path = single_path(command, &paths)?;
    Ok((path, paths.len() < arguments.len()))
}

fn single_path(command: &str, arguments: &[OsString]) -> Result<PathBuf, String> {
    for argument in arguments {
        if argument.as_encoded_bytes().starts_with(b"-") {
            let option = argument.to_string_lossy();
            return Err(format!("`{command}` has no option `{option}`"));
        }
    }
    match arguments {
        [] => Err(format!("`{command}` needs a path")),
        [path] => Ok(PathBuf::from(path)),
        _ => Err(format!("`{command}` takes one path")),
    }
}
