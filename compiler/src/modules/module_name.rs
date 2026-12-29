use std::path::{Path, PathBuf};

const SOURCE_SUFFIX: &str = ".otk";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleName {
    pub segments: Vec<String>,
}

impl ModuleName {
    pub fn of_file(path_below_root: &Path) -> ModuleName {
        let mut segments = Vec::new();
        for segment in path_below_root {
            segments.push(segment.to_string_lossy().into_owned());
        }
        if let Some(file_name) = segments.last_mut()
            && file_name.ends_with(SOURCE_SUFFIX)
        {
            file_name.truncate(file_name.len() - SOURCE_SUFFIX.len());
        }
        ModuleName { segments }
    }

    pub fn path_below_root(&self) -> PathBuf {
        PathBuf::from(format!("{}{SOURCE_SUFFIX}", self.segments.join("/")))
    }

    pub fn last(&self) -> &str {
        &self.segments[self.segments.len() - 1]
    }

    pub fn dotted(&self) -> String {
        self.segments.join(".")
    }
}
