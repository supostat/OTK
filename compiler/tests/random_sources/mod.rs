use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const PROGRAMS: &str = "100";
const SEED: &str = "1";

pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn run_script(script: &str, arguments: &[&str]) -> Output {
    Command::new("sh")
        .current_dir(repository_root())
        .arg(script)
        .args(arguments)
        .output()
        .expect("the script starts")
}

pub fn directory_of_random_programs(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old directory is removable");
    }
    fs::create_dir(&directory).expect("the directory is creatable");
    let path = directory.to_str().expect("a path in UTF-8");
    let output = run_script("tests/random-programs.sh", &[path, PROGRAMS, SEED]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    directory
}
