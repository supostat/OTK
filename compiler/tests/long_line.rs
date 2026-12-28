use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const SEMICOLONS: usize = 50_000;
const TIME_LIMIT: Duration = Duration::from_secs(10);

#[test]
fn every_semicolon_of_a_long_line_is_reported_in_time() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("long_line.otk");
    fs::write(&path, "a;".repeat(SEMICOLONS)).expect("the file is writable");
    let start = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_otk0"))
        .args([OsStr::new("check"), OsStr::new("--json"), path.as_os_str()])
        .output()
        .expect("otk0 starts");
    let elapsed = start.elapsed();
    let report = String::from_utf8_lossy(&output.stdout);
    let last_diagnostic = report.lines().last().unwrap_or_default();
    let last_column = format!("\"line\":1,\"col\":{},", 2 * SEMICOLONS);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(report.lines().count(), SEMICOLONS);
    assert!(last_diagnostic.contains(&last_column), "{last_diagnostic}");
    assert!(elapsed < TIME_LIMIT, "{elapsed:?}");
}
