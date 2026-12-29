use std::fs;
use std::path::Path;

pub fn text_of(directory: &Path, file: &str) -> String {
    fs::read_to_string(directory.join(file)).expect("the file is readable")
}
