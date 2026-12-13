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

/// A new temporary folder, deleted at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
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

/// The environment of the tests: the PATH of the process, and git with no
/// global or system setting.
fn env(folder: &Path) -> Vec<(OsString, OsString)> {
    vec![
        ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
        ("HOME".into(), folder.as_os_str().to_owned()),
    ]
}

/// Runs git for the setup of a test, with the isolated setting of 16b.
fn setup(folder: &Path, args: &[&str]) {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let program = ikarita_exec::find_program("git", Some(&path)).expect("git on the PATH");
    let call = ikarita_exec::Call::new(program, folder, Duration::from_secs(60))
        .env_clear()
        .env("PATH", &path)
        .env("HOME", folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .args(args);
    let finished = call.run().expect("git runs");
    assert!(
        finished.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&finished.stderr)
    );
}

fn git(folder: &Path) -> Git {
    Git::find(&env(folder)).expect("git on the PATH")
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
    assert_eq!(Git::find(&env).err(), Some(GitError::Missing));
    assert_eq!(Git::find(&[]).err(), Some(GitError::Missing));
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
fn the_variables_of_a_hook_do_not_reach_git() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    let other = folder.0.join("other");
    fs::create_dir_all(&repo).expect("a folder");
    fs::create_dir_all(&other).expect("a folder");
    setup(&repo, &["init", "-q"]);
    setup(&other, &["init", "-q"]);
    let mut env = env(&folder.0);
    env.push(("GIT_DIR".into(), other.join(".git").into_os_string()));
    env.push(("GIT_WORK_TREE".into(), other.clone().into_os_string()));
    let git = Git::find(&env).expect("git on the PATH");
    assert_eq!(git.toplevel(&repo).expect("a call"), Some(repo));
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
    fs::write(
        folder.0.join("git.text"),
        "#!/bin/sh\n[ \"$1\" = -C ] && [ \"$3\" = ls-files ] && { echo 'fatal: one' >&2; echo two >&2; exit 128; }\nexec /bin/sleep 5\n",
    )
    .expect("a script");
    // Another process writes the script, so that no thread of this process
    // has it open while a program starts (text file busy).
    let path = std::env::var_os("PATH").unwrap_or_default();
    let copy = ikarita_exec::find_program("cp", Some(&path)).expect("cp");
    ikarita_exec::Call::new(copy, &folder.0, Duration::from_secs(10))
        .args([folder.0.join("git.text"), script.clone()])
        .run()
        .expect("cp runs");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("a mode");
    let env = vec![("PATH".into(), bin.into_os_string())];
    let git = Git::find(&env)
        .expect("the fake git")
        .with_limit(Duration::from_millis(300));
    assert_eq!(
        git.working_paths(&folder.0).err(),
        Some(GitError::Failed {
            command: "git ls-files".to_owned(),
            message: "fatal: one".to_owned(),
            details: vec!["two".to_owned()],
        })
    );
    assert_eq!(
        git.version(&folder.0).err(),
        Some(GitError::Failed {
            command: "git --version".to_owned(),
            message: "it did not stop in 0 seconds".to_owned(),
            details: Vec::new(),
        })
    );
}
