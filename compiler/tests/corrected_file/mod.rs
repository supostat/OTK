use std::fs;
use std::path::Path;

#[track_caller]
pub fn replace_the_only(directory: &Path, file: &str, old: &str, new: &str) {
    let path = directory.join(file);
    let text = fs::read_to_string(&path).expect("the file is readable");
    assert_eq!(text.matches(old).count(), 1, "`{old}` in {file}");
    fs::write(path, text.replace(old, new)).expect("the file is writable");
}
