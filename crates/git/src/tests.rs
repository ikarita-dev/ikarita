//! The calls of git, in temporary repositories with no setting of the
//! developer (16b), and the version text.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use super::{Git, GitError, GitVersion, OLDEST};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Git 2.34, the first version that signs with SSH (`gpg.format ssh`);
/// an older git rejects the setting, and each later call fails.
pub(crate) const SSH_SIGNING: GitVersion = GitVersion {
    major: 2,
    minor: 34,
    patch: 0,
};

/// A new temporary folder, deleted at the end of the test.
pub(super) struct Folder(pub(super) PathBuf);

impl Folder {
    pub(super) fn new() -> Folder {
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("git-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a temporary folder");
        Folder(path.canonicalize().expect("a real folder"))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The setting of git in each test (16b): no global or system file, and a
/// fixed author and committer, as git gives them to a hook. With
/// `user.useConfigOnly`, git never guesses an identity from the user and
/// the computer, so a call with no identity fails on each computer, as on
/// a runner of CI, not only where the user has no name.
const ISOLATED: [(&str, &str); 9] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_CONFIG_COUNT", "1"),
    ("GIT_CONFIG_KEY_0", "user.useConfigOnly"),
    ("GIT_CONFIG_VALUE_0", "true"),
    ("GIT_AUTHOR_NAME", "Test Author"),
    ("GIT_AUTHOR_EMAIL", "author@example.com"),
    ("GIT_COMMITTER_NAME", "Test Author"),
    ("GIT_COMMITTER_EMAIL", "author@example.com"),
];

/// The environment of the tests: the PATH of the process, `HOME` in the
/// folder, and the isolated setting of git.
pub(super) fn env(folder: &Path) -> Vec<(OsString, OsString)> {
    let mut env: Vec<(OsString, OsString)> = vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
        ("HOME".into(), folder.as_os_str().to_owned()),
    ];
    env.extend(ISOLATED.map(|(key, value)| (key.into(), value.into())));
    env
}

/// A call of git with only the environment of the tests.
fn isolated_call(folder: &Path, home: &Path) -> ikarita_exec::Call {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let program = ikarita_exec::find_program("git", Some(&path)).expect("git on the PATH");
    env(home).into_iter().fold(
        ikarita_exec::Call::new(program, folder, Duration::from_secs(60)).env_clear(),
        |call, (key, value)| call.env(key, value),
    )
}

/// Runs git for the setup of a test, with the isolated setting of 16b.
pub(super) fn setup(folder: &Path, args: &[&str]) {
    setup_output(folder, args);
}

/// Runs git for a test, and gives its standard output.
pub(super) fn setup_output(folder: &Path, args: &[&str]) -> String {
    let call = isolated_call(folder, folder).args(args);
    let finished = call.run().expect("git runs");
    assert!(
        finished.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&finished.stderr)
    );
    String::from_utf8_lossy(&finished.stdout).into_owned()
}

/// Writes an executable file that a test or git then runs. The tests start
/// programs in many threads, and a program that another thread starts
/// holds a copy of each open file of this process from its `fork` to its
/// `exec`: if the executable is open for writing then, its start fails
/// with "text file busy" (Linux), also when git starts it as a hook. A
/// `rename` does not help (the copy belongs to the file, not to its
/// name), and a retry does not help a start by git. So `cp`, a process
/// that starts no program, writes the executable from a text file that is
/// never run, and exits before the test goes on (as `write_program` of
/// `ikarita-exec` and `tests/commands/executable.rs`).
pub(crate) fn write_executable(path: &Path, text: &str) {
    let source = path.with_extension("text");
    fs::write(&source, text).expect("a text file");
    let env_path = std::env::var_os("PATH").unwrap_or_default();
    let copy = ikarita_exec::find_program("cp", Some(&env_path)).expect("cp");
    let parent = path.parent().expect("a folder");
    let copied = ikarita_exec::Call::new(copy, parent, Duration::from_secs(60))
        .args([source.as_os_str(), path.as_os_str()])
        .run()
        .expect("cp runs");
    assert!(copied.success(), "cp: {}", path.display());
    fs::remove_file(&source).expect("no text file");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}

pub(super) fn git(folder: &Path) -> Git {
    Git::find(&env(folder), folder).expect("git on the PATH")
}

#[test]
fn reads_the_version_of_git() {
    let folder = Folder::new();
    let version = git(&folder.0).version(&folder.0).expect("a version");
    assert!(version.is_some_and(|version| version >= OLDEST));
}

#[test]
fn the_version_is_the_first_three_numbers() {
    let parse = |text: &str| GitVersion::parse(text).map(|version| version.to_string());
    assert_eq!(
        parse("git version 2.39.5 (Apple Git-154)\n").as_deref(),
        Some("2.39.5")
    );
    assert_eq!(parse("git version 2.31.8\n").as_deref(), Some("2.31.8"));
    assert_eq!(
        parse("git version 2.45.1.windows.1\n").as_deref(),
        Some("2.45.1")
    );
    assert_eq!(parse("git version 2.40\n"), None);
    assert_eq!(parse("version 2.40.1\n"), None);
    assert_eq!(parse("git version x.y.z\n"), None);
    assert!(GitVersion::parse("git version 2.30.0").expect("a version") < OLDEST);
    assert!(GitVersion::parse("git version 10.0.0").expect("a version") > OLDEST);
}

#[test]
fn git_is_missing_with_no_git_on_the_path() {
    let folder = Folder::new();
    let env = vec![("PATH".into(), folder.0.as_os_str().to_owned())];
    assert_eq!(Git::find(&env, &folder.0).err(), Some(GitError::Missing));
    assert_eq!(Git::find(&[], &folder.0).err(), Some(GitError::Missing));
}

#[test]
fn a_git_of_the_repository_is_left_out() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    std::fs::create_dir_all(folder.0.join(".git")).expect("a folder");
    let program = folder.0.join("git");
    std::fs::write(&program, "#!/bin/sh\n").expect("a program");
    let mode = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(&program, mode).expect("a mode");
    let env = vec![("PATH".into(), folder.0.as_os_str().to_owned())];
    assert_eq!(Git::find(&env, &folder.0).err(), Some(GitError::LeftOut));
}

#[test]
fn the_toplevel_of_a_working_folder_and_of_no_working_folder() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    fs::create_dir_all(repo.join("sub/deeper")).expect("folders");
    setup(&repo, &["init", "-q"]);
    setup(&folder.0, &["init", "-q", "--bare", "bare.git"]);
    fs::create_dir(folder.0.join("outside")).expect("a folder");
    let git = git(&folder.0);
    assert_eq!(git.toplevel(&repo).expect("a call"), Some(repo.clone()));
    assert_eq!(
        git.toplevel(&repo.join("sub/deeper")).expect("a call"),
        Some(repo.clone())
    );
    assert_eq!(git.toplevel(&repo.join(".git")).expect("a call"), None);
    assert_eq!(
        git.toplevel(&folder.0.join("bare.git")).expect("a call"),
        None
    );
    assert_eq!(
        git.toplevel(&folder.0.join("outside")).expect("a call"),
        None
    );
}

#[test]
fn the_index_that_git_gives_is_used() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    fs::create_dir_all(&repo).expect("a folder");
    setup(&repo, &["init", "-q"]);
    fs::write(repo.join(".gitignore"), "only-in-the-other-index.txt\n").expect("a file");
    fs::write(repo.join("only-in-the-other-index.txt"), "x").expect("a file");
    let other = folder.0.join("other-index");
    let finished = isolated_call(&repo, &folder.0)
        .env("GIT_INDEX_FILE", &other)
        .args(["add", "-f", "only-in-the-other-index.txt"])
        .run()
        .expect("git runs");
    assert!(finished.success());
    let listed = |env: Vec<(OsString, OsString)>| -> Vec<Vec<u8>> {
        Git::find(&env, &repo)
            .expect("git on the PATH")
            .working_paths(&repo)
            .expect("the paths")
    };
    assert_eq!(listed(env(&folder.0)), [b".gitignore".to_vec()]);
    let mut hook = env(&folder.0);
    hook.push(("GIT_INDEX_FILE".into(), other.into_os_string()));
    assert_eq!(
        listed(hook),
        [
            b".gitignore".to_vec(),
            b"only-in-the-other-index.txt".to_vec()
        ]
    );
}

#[test]
fn the_paths_of_the_working_folder() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    fs::create_dir_all(repo.join("src")).expect("a folder");
    setup(&repo, &["init", "-q"]);
    for (path, text) in [
        ("src/lib.rs", "x"),
        ("tracked.txt", "x"),
        (".gitignore", "ignored.txt\n"),
        ("ignored.txt", "x"),
        ("deleted.txt", "x"),
        ("with space.txt", "x"),
    ] {
        fs::write(repo.join(path), text).expect("a file");
    }
    symlink("tracked.txt", repo.join("link")).expect("a link");
    setup(
        &repo,
        &[
            "add",
            "src/lib.rs",
            "tracked.txt",
            "deleted.txt",
            ".gitignore",
        ],
    );
    fs::remove_file(repo.join("deleted.txt")).expect("a removal");
    fs::write(repo.join("untracked.txt"), "x").expect("a file");
    let paths = git(&folder.0).working_paths(&repo).expect("the paths");
    let paths: Vec<String> = paths
        .into_iter()
        .map(|path| String::from_utf8(path).expect("UTF-8"))
        .collect();
    // git lists a tracked file that is deleted, and a link; the caller
    // checks the disk.
    assert_eq!(
        paths,
        [
            ".gitignore",
            "deleted.txt",
            "link",
            "src/lib.rs",
            "tracked.txt",
            "untracked.txt",
            "with space.txt",
        ]
    );
}

#[test]
fn a_failed_call_gives_its_first_line_and_a_slow_call_its_limit() {
    let folder = Folder::new();
    let bin = folder.0.join("bin");
    fs::create_dir(&bin).expect("a folder");
    let script = bin.join("git");
    write_executable(
        &script,
        "#!/bin/sh\n[ \"$1\" = -C ] && [ \"$5\" = ls-files ] && { echo 'fatal: one' >&2; echo two >&2; exit 128; }\nexec /bin/sleep 5\n",
    );
    let env = vec![("PATH".into(), bin.into_os_string())];
    let git = Git::find(&env, &folder.0).expect("the fake git");
    // The first start of a new program is slow on macOS: the call that
    // must finish has a long limit.
    assert_eq!(
        git.working_paths(&folder.0).err(),
        Some(GitError::Failed {
            command: "git ls-files".to_owned(),
            message: "fatal: one".to_owned(),
            details: vec!["two".to_owned()],
        })
    );
    let git = git.with_limit(Duration::from_millis(300));
    assert_eq!(
        git.version(&folder.0).err(),
        Some(GitError::Failed {
            command: "git --version".to_owned(),
            message: "it did not stop in 0 seconds".to_owned(),
            details: Vec::new(),
        })
    );
}

#[test]
fn a_quoted_path_of_git() {
    use super::ignore::unquoted;
    assert_eq!(unquoted(b"docs/a.md"), b"docs/a.md");
    assert_eq!(unquoted(b"\"a\\nb\\t\\\"c\\\\\""), b"a\nb\t\"c\\");
    assert_eq!(unquoted(b"\"\\303\\251\\033\""), "é\x1b".as_bytes());
}
