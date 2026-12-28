use std::path::Path;
use std::process::Command;

pub fn assert_suite_passes(paths: &[&str]) {
    let output = Command::new("sh")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .arg("tests/conformance.sh")
        .arg(env!("CARGO_BIN_EXE_otk0"))
        .args(paths)
        .output()
        .expect("the conformance runner starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
