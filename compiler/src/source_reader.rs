use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::directory_listing::DirectoryListing;

pub fn source_paths(path: &Path) -> Result<Vec<PathBuf>, String> {
    if !is_directory(path)? {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut found = Vec::new();
    let mut directories = vec![path.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let listing = DirectoryListing::read(&directory)?;
        for name in listing.directories {
            directories.push(directory.join(name));
        }
        for name in listing.sources {
            found.push(directory.join(name));
        }
    }
    if found.is_empty() {
        return Err(format!("no .otk files below `{}`", path.display()));
    }
    found.sort();
    Ok(found)
}

pub fn is_directory(path: &Path) -> Result<bool, String> {
    let metadata = fs::metadata(path).map_err(|error| unreadable(path, &error))?;
    Ok(metadata.is_dir())
}

pub fn read_source(file: &Path) -> Result<Vec<u8>, String> {
    fs::read(file).map_err(|error| unreadable(file, &error))
}

pub fn unreadable(path: &Path, error: &io::Error) -> String {
    format!("cannot read `{}`: {error}", path.display())
}
