//! The executable files that a test writes and then runs, or that git runs
//! for it (fake programs, hook scripts, copies of the binary), with no
//! "text file busy" (ETXTBSY) on Linux.
//!
//! Why another process writes each executable: the tests run in many
//! threads, and each thread starts programs. A program that another thread
//! starts gets a copy of each open file of this process from its `fork`
//! until its `exec`. When one of those copies is an executable that this
//! process has open for writing, `execve` of that executable fails with
//! ETXTBSY, both in the test and in git when it runs a hook. A write to a
//! temporary name and a `rename` do not help: the inherited copy belongs
//! to the file, not to its name. A retry of the start helps only a start
//! by the test, not a hook that git starts. So this process never opens an
//! executable for writing: it writes the text to a file that is never
//! run, and `cp`, a process with one thread that starts no program, writes
//! the executable and exits, which closes its copy before the test goes
//! on. The same rule is in `crates/exec/src/support.rs` and
//! `crates/git/src/tests.rs`, which cannot use this file.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Copies the file to the path with `cp`, and makes it executable.
pub fn copy_executable(from: &Path, to: &Path) {
    let copied = Command::new("/bin/cp")
        .arg(from)
        .arg(to)
        .status()
        .expect("cp runs");
    assert!(copied.success(), "cp {} {}", from.display(), to.display());
    fs::set_permissions(to, fs::Permissions::from_mode(0o755)).expect("a mode");
}

/// Writes an executable file with the text, through `cp` (see above). The
/// text goes first to a file in the temporary folder of the system, so the
/// folder of the executable (a folder of hooks, for example) never shows
/// another file.
pub fn write_executable(path: &Path, text: impl AsRef<[u8]>) {
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    let source: PathBuf = std::env::temp_dir().join(format!(
        "ikarita-executable-{}-{number}.text",
        std::process::id()
    ));
    fs::write(&source, text).expect("a text file");
    copy_executable(&source, path);
    fs::remove_file(&source).expect("no text file");
}
