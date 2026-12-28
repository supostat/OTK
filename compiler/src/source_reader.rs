use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn source_paths(path: &Path) -> Result<Vec<PathBuf>, String> {
    let metadata = fs::metadata(path).map_err(|error| unreadable(path, &error))?;
    if !metadata.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut found = Vec::new();
    let mut directories = vec![path.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(&directory).map_err(|error| unreadable(&directory, &error))? {
            let entry = entry.map_err(|error| unreadable(&directory, &error))?;
            let entry_path = entry.path();
            let entry_type = entry
                .file_type()
                .map_err(|error| unreadable(&entry_path, &error))?;
            if entry_type.is_dir() {
                directories.push(entry_path);
            } else if has_source_extension(&entry_path) && entry_path.is_file() {
                found.push(entry_path);
            }
        }
    }
    if found.is_empty() {
        return Err(format!("no .otk files below `{}`", path.display()));
    }
    found.sort();
    Ok(found)
}

pub fn read_source(file: &Path) -> Result<Vec<u8>, String> {
    fs::read(file).map_err(|error| unreadable(file, &error))
}

fn has_source_extension(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "otk")
}

fn unreadable(path: &Path, error: &io::Error) -> String {
    format!("cannot read `{}`: {error}", path.display())
}
