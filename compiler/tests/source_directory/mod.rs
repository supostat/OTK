use std::fs;
use std::path::{Path, PathBuf};

pub fn directory_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old directory is removable");
    }
    for (file, text) in files {
        let path = directory.join(file);
        let parent = path.parent().expect("a file has a parent directory");
        fs::create_dir_all(parent).expect("the directory is creatable");
        fs::write(path, text).expect("the file is writable");
    }
    directory
}

pub fn text_of(directory: &Path, file: &str) -> String {
    fs::read_to_string(directory.join(file)).expect("the file is readable")
}
