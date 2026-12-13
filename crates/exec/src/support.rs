//! Helpers of the tests: temporary folders and fake programs.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// The argument of the first run of a fake program: the program exits at
/// once. The first start of a new executable is slow on macOS (the system
/// checks it), so the tests that measure time run a program that the
/// system already knows.
const WARM: &str = "--warm-up";

/// A new empty folder, deleted at the end of the test.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> TempDir {
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("exec-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a temporary folder");
        TempDir(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes an executable `sh` script with the body in the folder, and runs
/// it one time with `WARM`.
///
/// The tests start programs in many threads. A program that another
/// thread starts gets a copy of each open file of this process until it
/// runs; when that copy is the new script open for writing, the start of
/// the script fails ("text file busy" on Linux). So this process never
/// opens the script for writing: `cp`, another process, writes it from a
/// text file that is never run.
pub fn write_program(folder: &Path, name: &str, body: &str) -> PathBuf {
    let path = folder.join(name);
    let text = folder.join(format!("{name}.text"));
    fs::write(
        &text,
        format!("#!/bin/sh\n[ \"$1\" = {WARM} ] && exit 0\n{body}\n"),
    )
    .expect("a fake program");
    let copied = Command::new("/bin/cp")
        .arg(&text)
        .arg(&path)
        .status()
        .expect("cp");
    assert!(copied.success());
    fs::remove_file(&text).expect("no text file");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("an executable");
    let warm = Command::new(&path).arg(WARM).status().expect("a first run");
    assert!(warm.success());
    path
}

/// The lines of a text.
pub fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::to_owned)
        .collect()
}
