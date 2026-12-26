//! The examples of the safety rule, `committed-map-safety` and
//! `committed-map-safety-path`, with the procedure of 09e ("The test of
//! the safety rule"): the copy of `repo/` with its `docs/ikarita/` in a
//! new git repository, `ikarita map` with the tool version `0.0.0` and
//! `CI=true`, then standard error against `expected/messages.txt` and the
//! folder against `expected/docs/ikarita/`. The run is the run of the
//! tool in this process, because only a test can give the version
//! `0.0.0`. With `IKARITA_UPDATE_EXAMPLES` the test writes the expected
//! files (03b).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use super::harness::{TestRepo, example, files};

/// The version of the tool that the tests of the examples give (09e).
const VERSION: &str = "0.0.0";

/// Runs the tool in this process in the repository: the exit code, the
/// standard output and the standard error.
fn run_tool(repo: &TestRepo, args: &[&str]) -> (i32, String, String) {
    let mut env: Vec<(OsString, OsString)> = repo
        .command(args)
        .get_envs()
        .filter_map(|(key, value)| Some((key.to_owned(), value?.to_owned())))
        .collect();
    env.push(("CI".into(), "true".into()));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = ikarita::cli::run(ikarita::cli::Context {
        waiting: None,
        args: args.iter().map(OsString::from).collect(),
        folder: repo.root.clone(),
        env,
        version: VERSION.to_owned(),
        release: true,
        out: &mut out,
        err: &mut err,
        out_terminal: false,
        err_terminal: false,
        in_terminal: false,
    });
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// The update mode of `IKARITA_UPDATE_EXAMPLES` (03b): `1` or `new`.
fn updating() -> bool {
    matches!(
        std::env::var("IKARITA_UPDATE_EXAMPLES").as_deref(),
        Ok("1" | "new")
    )
}

/// Compares (or writes) `expected/messages.txt` and
/// `expected/docs/ikarita/` with the result of the run.
fn compare_expected(name: &str, repo: &TestRepo, stderr: &str) {
    let expected = example(name).join("expected");
    let messages = expected.join("messages.txt");
    let folder = expected.join("docs/ikarita");
    let made = repo.map_folder();
    if updating() {
        fs::create_dir_all(&expected).expect("a folder");
        fs::write(&messages, stderr).expect("messages.txt");
        let _ = fs::remove_dir_all(&folder);
        write_all(&folder, &made);
    }
    let want = fs::read_to_string(&messages).expect("expected/messages.txt");
    let want_lines: Vec<&str> = want.lines().collect();
    let got_lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(got_lines, want_lines, "example {name}: standard error");
    assert!(
        files(&folder) == made,
        "example {name}: docs/ikarita/ is not expected/docs/ikarita/: {:?} against {:?}",
        made.keys().collect::<Vec<_>>(),
        files(&folder).keys().collect::<Vec<_>>()
    );
}

fn write_all(folder: &Path, files: &BTreeMap<String, Vec<u8>>) {
    for (path, bytes) in files {
        let target = folder.join(path);
        fs::create_dir_all(target.parent().expect("a parent")).expect("a folder");
        fs::write(target, bytes).expect("a file");
    }
}

#[test]
fn committed_map_safety() {
    let name = "committed-map-safety";
    let repo = TestRepo::with_example(name);
    let (code, _, stderr) = run_tool(&repo, &["map"]);
    assert_eq!(code, 0, "{stderr}");
    compare_expected(name, &repo, &stderr);
    let made = repo.map_folder();
    assert!(made.contains_key("team-notes.md"), "the foreign file stays");
    assert!(!made.contains_key(".ikarita-0123456789abcdef.tmp"));
    assert!(!made.contains_key("crate/shop-labels-old.md"));
    assert!(
        !repo
            .root
            .join("docs/ikarita/crate/shop-labels-old")
            .exists()
    );
    let (code, stdout, _) = run_tool(&repo, &["check"]);
    assert_eq!(code, 1);
    assert!(
        stdout.starts_with("foreign   docs/ikarita/team-notes.md\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains(": 0 different, 0 missing, 0 extra, 1 foreign.\n"),
        "{stdout}"
    );
}

#[test]
fn committed_map_safety_path() {
    let name = "committed-map-safety-path";
    let repo = TestRepo::with_example(name);
    let (code, stdout, stderr) = run_tool(&repo, &["map"]);
    assert_eq!(code, 2);
    assert_eq!(stdout, "");
    compare_expected(name, &repo, &stderr);
    assert!(
        repo.map_folder() == files(&example(name).join("repo/docs/ikarita")),
        "nothing was written"
    );
}
