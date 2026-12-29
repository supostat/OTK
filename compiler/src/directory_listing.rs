use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;

use crate::source_reader::unreadable;

const SOURCE_EXTENSION: &str = "otk";

pub struct DirectoryListing {
    pub directories: BTreeSet<OsString>,
    pub sources: BTreeSet<OsString>,
}

impl DirectoryListing {
    pub fn read(directory: &Path) -> Result<DirectoryListing, String> {
        match read_entries(directory) {
            Ok(listing) => Ok(listing),
            Err(error) => Err(unreadable(directory, &error)),
        }
    }

    fn add(&mut self, entry: &DirEntry) -> io::Result<()> {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            self.directories.insert(entry.file_name());
        } else if path.extension() == Some(OsStr::new(SOURCE_EXTENSION)) && path.is_file() {
            self.sources.insert(entry.file_name());
        }
        Ok(())
    }
}

fn read_entries(directory: &Path) -> io::Result<DirectoryListing> {
    let mut listing = DirectoryListing {
        directories: BTreeSet::new(),
        sources: BTreeSet::new(),
    };
    for entry in fs::read_dir(existing_path(directory))? {
        listing.add(&entry?)?;
    }
    Ok(listing)
}

pub fn existing_path(path: &Path) -> &Path {
    if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    }
}
