use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::directory_listing::{DirectoryListing, existing_path};
use crate::source_reader::{is_directory, unreadable};

pub struct ModuleRoot {
    pub directory: PathBuf,
    listings: BTreeMap<PathBuf, DirectoryListing>,
}

impl ModuleRoot {
    pub fn new(directory: PathBuf) -> ModuleRoot {
        ModuleRoot {
            directory,
            listings: BTreeMap::new(),
        }
    }

    pub fn holds(&mut self, path_below_root: &Path) -> Result<bool, String> {
        let mut directory = self.directory.clone();
        for segment in &directory_of(path_below_root) {
            if !self.listing_of(&directory)?.directories.contains(segment) {
                return Ok(false);
            }
            directory.push(segment);
        }
        let file_name = last_name(path_below_root);
        Ok(self.listing_of(&directory)?.sources.contains(&file_name))
    }

    fn listing_of(&mut self, directory: &Path) -> Result<&DirectoryListing, String> {
        if !self.listings.contains_key(directory) {
            let listing = DirectoryListing::read(directory)?;
            self.listings.insert(directory.to_path_buf(), listing);
        }
        Ok(&self.listings[directory])
    }
}

pub fn path_below_root(file: &Path, root: &Path) -> Result<PathBuf, String> {
    if !is_directory(root)? {
        return Err(format!("`{}` is no directory", root.display()));
    }
    if is_directory(file)? {
        return Err(format!(
            "`--root` goes with a file, and `{}` is a directory",
            file.display()
        ));
    }
    let resolved_root = resolved(root)?;
    if !resolved(file)?.starts_with(&resolved_root) {
        return Err(outside_of_root(file, root));
    }
    match resolved(&directory_of(file))?.strip_prefix(&resolved_root) {
        Ok(directory_below_root) => Ok(directory_below_root.join(name_on_disk(file))),
        Err(_) => Err(outside_of_root(file, root)),
    }
}

pub fn outside_of_root(file: &Path, root: &Path) -> String {
    format!(
        "`{}` does not lie below the module root `{}`",
        file.display(),
        root.display()
    )
}

pub fn directory_of(file: &Path) -> PathBuf {
    match file.parent() {
        Some(directory) => directory.to_path_buf(),
        None => PathBuf::new(),
    }
}

pub fn name_on_disk(file: &Path) -> OsString {
    let spelled_name = last_name(file);
    match fs::canonicalize(file) {
        Ok(path) if last_name(&path).eq_ignore_ascii_case(&spelled_name) => last_name(&path),
        _ => spelled_name,
    }
}

fn last_name(path: &Path) -> OsString {
    match path.file_name() {
        Some(name) => name.to_os_string(),
        None => path.as_os_str().to_os_string(),
    }
}

fn resolved(path: &Path) -> Result<PathBuf, String> {
    match fs::canonicalize(existing_path(path)) {
        Ok(resolved_path) => Ok(resolved_path),
        Err(error) => Err(unreadable(path, &error)),
    }
}
