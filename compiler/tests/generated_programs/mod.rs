use std::env;
use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::numbers_of_a_run::{programs_in, seeds_in};

pub fn seeds_of_this_run(default: RangeInclusive<u32>) -> RangeInclusive<u32> {
    let value = variable("OTK0_SEEDS");
    seeds_in(value.as_deref(), default).unwrap_or_else(|problem| panic!("{problem}"))
}

pub fn programs_of_each_seed() -> usize {
    let value = variable("OTK0_PROGRAMS");
    programs_in(value.as_deref()).unwrap_or_else(|problem| panic!("{problem}"))
}

fn variable(name: &str) -> Option<String> {
    let value = env::var_os(name)?;
    let text = value.into_string();
    Some(text.unwrap_or_else(|value| panic!("{name} is no text in UTF-8: {value:?}")))
}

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

pub fn directory_of_programs(generator: &str, name: &str, seed: u32) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}_{seed}"));
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old directory is removable");
    }
    fs::create_dir(&directory).expect("the directory is creatable");
    let path = directory.to_str().expect("a path in UTF-8");
    let programs = programs_of_each_seed().to_string();
    let output = run_script(generator, &[path, &programs, &seed.to_string()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    println!("seed {seed}: {programs} programs in {path}");
    directory
}
