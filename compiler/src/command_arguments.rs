use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

const ROOT_OPTION: &str = "--root";

pub struct CommandArguments {
    pub path: PathBuf,
    pub root: Option<PathBuf>,
    pub has_own_option: bool,
}

impl CommandArguments {
    pub fn parse(
        command: &str,
        arguments: &[OsString],
        own_option: Option<&str>,
    ) -> Result<CommandArguments, String> {
        let mut paths = Vec::new();
        let mut root = None;
        let mut has_own_option = false;
        let mut position = 0;
        while position < arguments.len() {
            let argument = arguments[position].as_os_str();
            position += 1;
            if argument == ROOT_OPTION {
                if root.is_some() {
                    return Err(format!("`{ROOT_OPTION}` is given twice"));
                }
                root = Some(root_directory(arguments, position)?);
                position += 1;
            } else if own_option.map(OsStr::new) == Some(argument) {
                has_own_option = true;
            } else if is_option(argument) {
                let option = argument.to_string_lossy();
                return Err(format!("`{command}` has no option `{option}`"));
            } else {
                paths.push(PathBuf::from(argument));
            }
        }
        if paths.len() > 1 {
            return Err(format!("`{command}` takes one path"));
        }
        match paths.pop() {
            Some(path) => Ok(CommandArguments {
                path,
                root,
                has_own_option,
            }),
            None => Err(format!("`{command}` needs a path")),
        }
    }
}

fn root_directory(arguments: &[OsString], position: usize) -> Result<PathBuf, String> {
    match arguments.get(position) {
        Some(directory) if !is_option(directory) => Ok(PathBuf::from(directory)),
        _ => Err(format!("`{ROOT_OPTION}` needs a directory")),
    }
}

fn is_option(argument: &OsStr) -> bool {
    argument.as_encoded_bytes().starts_with(b"-")
}
