//! Helpers of the tests: temporary folders and fake programs.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{RwLock, RwLockReadGuard};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// The tests write a program and start programs at the same time. A
/// program that another thread starts can hold the file of a new fake
/// program open for a short time (Linux: "text file busy"). So a test
/// writes a program only when no test starts one.
static PROGRAMS: RwLock<()> = RwLock::new(());

/// Holds the right to start programs; see `PROGRAMS`.
pub fn starting() -> RwLockReadGuard<'static, ()> {
    PROGRAMS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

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

/// Writes an executable `sh` script with the body in the folder.
pub fn write_program(folder: &Path, name: &str, body: &str) -> PathBuf {
    let _guard = PROGRAMS
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let path = folder.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("a fake program");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("an executable");
    path
}

/// The lines of a text.
pub fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::to_owned)
        .collect()
}
