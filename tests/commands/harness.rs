//! The temporary git repository of a test of the commands (10e, 16b): a
//! new folder outside the repository of ikarita, with `home/`, `tmp/` and
//! the repository in `repo/`; git with no setting of the developer, a
//! fixed author and fixed dates, and no work in the background; and the
//! run of the built binary with a fixed `HOME`, `XDG_*` and `TMPDIR`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "tool_path.rs"]
mod tool_path;
pub use tool_path::path_without_tool;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// The built binary of the tool.
pub const BINARY: &str = env!("CARGO_BIN_EXE_ikarita");

/// The variable that makes the test binary act as a release build (11c,
/// "The builds").
pub const RELEASE_VARIABLE: &str = "IKARITA_TEST_RELEASE_BUILD";

/// Two Wrangler files that give one stable name to two parts (02d): the map
/// always stops for them.
pub const ONE_NAME: [(&str, &str); 2] = [
    (
        "x/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\n",
    ),
    (
        "y/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\nscript_name = \"x\"\n",
    ),
];

/// The folder of an example repository.
pub fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name)
}

/// What one run of the binary gives.
#[derive(Debug)]
pub struct Ran {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub struct TestRepo {
    folder: PathBuf,
    pub root: PathBuf,
}

impl TestRepo {
    /// A new folder with an empty git repository in `repo/`.
    pub fn new() -> TestRepo {
        let number = COUNTER.fetch_add(1, Ordering::SeqCst);
        let folder =
            std::env::temp_dir().join(format!("commands-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        for sub in ["home", "tmp", "repo"] {
            fs::create_dir_all(folder.join(sub)).expect("a test folder");
        }
        let folder = folder.canonicalize().expect("a real folder");
        let root = folder.join("repo");
        let repo = TestRepo { folder, root };
        repo.git(&["-c", "init.defaultBranch=main", "init", "-q"]);
        repo
    }

    /// A repository with the files of `repo/` of the example, committed.
    pub fn with_example(name: &str) -> TestRepo {
        let repo = TestRepo::new();
        repo.copy(&example(name).join("repo"));
        repo.commit_all();
        repo
    }

    /// Copies each regular file of the folder into the repository.
    pub fn copy(&self, from: &Path) {
        for (path, bytes) in files(from) {
            self.write_bytes(&path, &bytes);
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Writes a file, with its folders.
    pub fn write(&self, path: &str, text: &str) {
        self.write_bytes(path, text.as_bytes());
    }

    pub fn write_bytes(&self, path: &str, bytes: &[u8]) {
        let full = self.root.join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("a folder");
        fs::write(full, bytes).expect("a file");
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join(path)).expect("a file")
    }

    /// `git add -A` and a commit. The hooks of the tool do not run: the
    /// tests of the commands test `map` and `check`; the tests of
    /// freshness test the hooks.
    pub fn commit_all(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--no-verify", "--allow-empty", "-m", "test"]);
    }

    /// The variables of the isolated environment (16b).
    fn isolated(&self) -> Vec<(OsString, OsString)> {
        let home = self.folder.join("home");
        let mut env: Vec<(OsString, OsString)> = [
            ("GIT_CONFIG_GLOBAL", OsString::from("/dev/null")),
            ("GIT_CONFIG_NOSYSTEM", OsString::from("1")),
            ("GIT_CONFIG_COUNT", OsString::from("4")),
            ("GIT_CONFIG_KEY_0", OsString::from("maintenance.auto")),
            ("GIT_CONFIG_VALUE_0", OsString::from("false")),
            ("GIT_CONFIG_KEY_1", OsString::from("gc.auto")),
            ("GIT_CONFIG_VALUE_1", OsString::from("0")),
            ("GIT_CONFIG_KEY_2", OsString::from("core.fsmonitor")),
            ("GIT_CONFIG_VALUE_2", OsString::from("false")),
            // No identity guessed from the user and the computer: a git
            // call with no identity fails on each computer, as on CI.
            ("GIT_CONFIG_KEY_3", OsString::from("user.useConfigOnly")),
            ("GIT_CONFIG_VALUE_3", OsString::from("true")),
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
            // The test binary is a build from source; the tests of the
            // other rules run it as a release build (11c, "The builds").
            (RELEASE_VARIABLE, OsString::from("1")),
            // `open` refuses the browser of the person who runs the tests,
            // and a server that a test leaves stops soon (23c).
            ("IKARITA_TEST_RUN", OsString::from("1")),
            ("IKARITA_TEST_QUIET_MS", OsString::from("20000")),
            // The block of AGENTS.md (D340) is off, so that the tests of
            // the other rules see only their files; the tests of the
            // block set the variable empty.
            ("IKARITA_NO_AGENTS", OsString::from("1")),
        ]
        .into_iter()
        .map(|(key, value)| (OsString::from(key), value))
        .collect();
        env.extend(toolchains());
        env
    }

    /// Runs git in the repository, for the setup of a test.
    pub fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .env_clear()
            .envs(self.isolated())
            .env("PATH", path_without_tool())
            .arg("-C")
            .arg(&self.root)
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// The command of the binary in the folder of the repository, with the
    /// isolated environment and the PATH of the process.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BINARY);
        command
            .env_clear()
            .envs(self.isolated())
            .env("PATH", path_without_tool())
            .current_dir(&self.root)
            .args(args)
            .stdin(Stdio::null());
        command
    }

    /// Runs the binary with the arguments.
    pub fn run(&self, args: &[&str]) -> Ran {
        ran(self.command(args).output().expect("the binary runs"))
    }

    /// Runs the binary with more variables.
    pub fn run_with(&self, args: &[&str], env: &[(&str, &OsString)]) -> Ran {
        let mut command = self.command(args);
        for (key, value) in env {
            command.env(key, value);
        }
        ran(command.output().expect("the binary runs"))
    }

    /// Each file under the root, also in `.git`, with its bytes.
    pub fn all_files(&self) -> BTreeMap<String, Vec<u8>> {
        files(&self.root)
    }

    /// Each file of `docs/ikarita/`, with its bytes.
    pub fn map_folder(&self) -> BTreeMap<String, Vec<u8>> {
        files(&self.root.join("docs/ikarita"))
    }
}

impl Drop for TestRepo {
    fn drop(&mut self) {
        make_writable(&self.folder);
        let _ = fs::remove_dir_all(&self.folder);
    }
}

pub fn ran(output: std::process::Output) -> Ran {
    Ran {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// The variables that `cargo` and `go` of the developer need with a new
/// `HOME`: where rustup and cargo keep their files, and the caches of go,
/// so that a test does not fill a new cache.
fn toolchains() -> Vec<(OsString, OsString)> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut env = Vec::new();
    for (key, default) in [("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")] {
        match (std::env::var_os(key), &home) {
            (Some(value), _) => env.push((key.into(), value)),
            (None, Some(home)) => env.push((key.into(), home.join(default).into_os_string())),
            (None, None) => {}
        }
    }
    for key in ["RUSTUP_TOOLCHAIN", "GOROOT", "GOCACHE", "GOMODCACHE"] {
        if let Some(value) = std::env::var_os(key) {
            env.push((key.into(), value));
        }
    }
    env
}

/// Each regular file under the folder, by its path with `/`. A symbolic
/// link is not followed.
pub fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((path, prefix)) = folders.pop() {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = format!("{prefix}{name}");
            let kind = entry.file_type().expect("a type");
            if kind.is_dir() {
                folders.push((entry.path(), format!("{relative}/")));
            } else if kind.is_file() {
                found.insert(relative, fs::read(entry.path()).expect("a file"));
            }
        }
    }
    found
}

/// Gives each folder under the folder its write permission back, so that
/// the folder can be removed after a test of a read-only folder.
pub fn make_writable(folder: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o755));
            make_writable(&entry.path());
        }
    }
}

/// The lines of the setup of a first map in a clone on a computer (11b).
pub const SETUP_LINES: &str = "ikarita: installed the git hooks pre-commit, pre-merge-commit, post-commit and post-merge; they keep the map current at each commit and merge.
ikarita: set the merge driver \"ikarita\" in the git setting of this clone.
ikarita: wrote .github/workflows/ikarita.yml; CI checks the map at each push and pull request.
";

/// Standard error without the lines of the setup and of its repair
/// (11b), for a test whose subject is not the setup.
pub fn without_setup(text: &str) -> String {
    const STARTS: [&str; 4] = [
        "ikarita: installed the git hooks ",
        "ikarita: set the merge driver ",
        "ikarita: wrote .github/workflows/ikarita.yml",
        "ikarita: installed no git hook ",
    ];
    text.lines()
        .filter(|line| !STARTS.iter().any(|start| line.starts_with(start)))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The text of the output with the version of the build in place of the
/// version of the spec (16b).
pub fn with_spec_version(text: &str) -> String {
    text.replace(env!("CARGO_PKG_VERSION"), "0.1.0")
}

/// A note on the standard error of the test process, which the test
/// runner does not capture, so that a log of CI shows it: for a test
/// that does not run on this system.
pub fn note(text: &str) {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr().lock(),
        "note: {text}; the test did not run"
    );
}
