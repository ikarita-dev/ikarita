//! A temporary git repository for the tests of the tasks (16b): a new
//! folder outside the repository, with no setting of the developer, and
//! deleted at the end.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::git::GitEnv;

static NEXT: AtomicU32 = AtomicU32::new(0);

pub struct TestRepo {
    folder: PathBuf,
    root: PathBuf,
    inherited: Vec<(OsString, OsString)>,
}

impl TestRepo {
    /// Makes a new folder with `home/`, `tmp/` and an empty git repository
    /// in `repo/`.
    pub fn new() -> TestRepo {
        TestRepo::with_inherited(Vec::new())
    }

    /// The same, as if the process also had the variables `extra` (for
    /// example the variables of a git hook).
    pub fn with_inherited(extra: Vec<(OsString, OsString)>) -> TestRepo {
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
        let mut inherited: Vec<(OsString, OsString)> = std::env::vars_os().collect();
        inherited.extend(extra);
        let repo = TestRepo {
            folder,
            root,
            inherited,
        };
        repo.git(&["-c", "init.defaultBranch=main", "init", "-q"]);
        repo
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The isolated environment of 16b for each git call of a test and of
    /// the task under test. Git also does no work in the background: a
    /// `git commit` starts `git maintenance run --auto --detach`, which
    /// holds `.git/objects/maintenance.lock` for a short time after the
    /// commit, and a test that reads the `.git` folder could see it.
    pub fn env(&self) -> GitEnv {
        let home = self.folder.join("home");
        let parent = self.folder.parent().unwrap_or(&self.folder);
        let set: Vec<(OsString, OsString)> = [
            ("GIT_CONFIG_COUNT", OsString::from("5")),
            ("GIT_CONFIG_KEY_0", OsString::from("maintenance.auto")),
            ("GIT_CONFIG_VALUE_0", OsString::from("false")),
            ("GIT_CONFIG_KEY_1", OsString::from("maintenance.autoDetach")),
            ("GIT_CONFIG_VALUE_1", OsString::from("false")),
            ("GIT_CONFIG_KEY_2", OsString::from("gc.auto")),
            ("GIT_CONFIG_VALUE_2", OsString::from("0")),
            ("GIT_CONFIG_KEY_3", OsString::from("core.fsmonitor")),
            ("GIT_CONFIG_VALUE_3", OsString::from("false")),
            // No identity guessed from the user and the computer: a git
            // call with no identity fails on each computer, as on CI.
            ("GIT_CONFIG_KEY_4", OsString::from("user.useConfigOnly")),
            ("GIT_CONFIG_VALUE_4", OsString::from("true")),
            ("GIT_CONFIG_GLOBAL", OsString::from("/dev/null")),
            ("GIT_CONFIG_NOSYSTEM", OsString::from("1")),
            ("GIT_CEILING_DIRECTORIES", parent.as_os_str().to_owned()),
            ("GIT_AUTHOR_NAME", OsString::from("Test Author")),
            ("GIT_AUTHOR_EMAIL", OsString::from("author@example.com")),
            ("GIT_AUTHOR_DATE", OsString::from("2026-01-01T00:00:00Z")),
            ("GIT_COMMITTER_NAME", OsString::from("Test Author")),
            ("GIT_COMMITTER_EMAIL", OsString::from("author@example.com")),
            ("GIT_COMMITTER_DATE", OsString::from("2026-01-01T00:00:00Z")),
            ("HOME", home.clone().into_os_string()),
            ("XDG_CACHE_HOME", home.join(".cache").into_os_string()),
            ("XDG_DATA_HOME", home.join(".local/share").into_os_string()),
            ("TMPDIR", self.folder.join("tmp").into_os_string()),
        ]
        .into_iter()
        .map(|(key, value)| (OsString::from(key), value))
        .collect();
        GitEnv::new(self.inherited.clone(), set)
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

    /// Makes a commit of the index.
    pub fn commit(&self) {
        self.git(&["commit", "-q", "--allow-empty", "-m", "test"]);
    }

    /// Runs git in this repository and gives what it writes.
    pub fn git_output(&self, args: &[&str]) -> Vec<u8> {
        let output = self
            .env()
            .command(&self.root)
            .args(args)
            .output()
            .expect("run git");
        assert!(output.status.success(), "git {args:?} failed");
        output.stdout
    }

    fn git(&self, args: &[&str]) {
        let status = self
            .env()
            .command(&self.root)
            .args(args)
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
