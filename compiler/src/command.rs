use std::ffi::OsString;
use std::path::PathBuf;

const JSON_OPTION: &str = "--json";

pub enum Command {
    Lex { file: PathBuf },
    Parse { file: PathBuf },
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
            Some("check") => {
                let mut paths = rest.to_vec();
                paths.retain(|argument| argument != JSON_OPTION);
                let json = paths.len() < rest.len();
                let path = single_path("check", &paths)?;
                Ok(Command::Check { path, json })
            }
            _ => Err(format!("unknown command `{}`", name.to_string_lossy())),
        }
    }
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
