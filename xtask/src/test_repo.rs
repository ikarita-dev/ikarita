//! A temporary git repository for the tests of the tasks (16b): a new
//! folder outside the repository, with no setting of the developer, and
//! deleted at the end.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicU32 = AtomicU32::new(0);

pub struct TestRepo {
    folder: PathBuf,
    root: PathBuf,
}

impl TestRepo {
    /// Makes a new folder with `home/`, `tmp/` and an empty git repository
    /// in `repo/`.
    pub fn new() -> TestRepo {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let unique = format!(
            "xtask-test-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst),
            nanos
        );
        let folder = std::env::temp_dir().join(unique);
        let root = folder.join("repo");
        for sub in ["home", "tmp", "repo"] {
            std::fs::create_dir_all(folder.join(sub)).expect("make the test folder");
        }
        let repo = TestRepo { folder, root };
        repo.git(&["-c", "init.defaultBranch=main", "init", "-q"]);
        repo
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes a file, with its folders.
    pub fn write(&self, path: &str, text: &str) {
        let full = self.root.join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("make the folder of a test file");
        }
        std::fs::write(full, text).expect("write a test file");
    }

    /// Writes a file of `count` lines, each ending with a new line.
    pub fn write_lines(&self, path: &str, count: usize) {
        self.write(path, &"x\n".repeat(count));
    }

    /// Puts each file of the folder in the index of git, so git tracks it.
    pub fn track_all(&self) {
        self.git(&["add", "-A"]);
    }

    fn git(&self, args: &[&str]) {
        let home = self.folder.join("home");
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Test Author")
            .env("GIT_AUTHOR_EMAIL", "author@example.com")
            .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
            .env("GIT_COMMITTER_NAME", "Test Author")
            .env("GIT_COMMITTER_EMAIL", "author@example.com")
            .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
            .env("HOME", &home)
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("TMPDIR", self.folder.join("tmp"))
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }
}

impl Drop for TestRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}
