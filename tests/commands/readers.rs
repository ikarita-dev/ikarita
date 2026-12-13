//! The errors of the readers through the commands (10d, "The errors of
//! the readers"): `map` and `check` give them, with exit 2, and write
//! nothing.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::harness::{TestRepo, example};
use super::messages::assert_error;

/// A folder of the PATH with only a `git` that runs the real git, so that
/// `cargo` and `go` are not found.
fn only_git(repo: &TestRepo) -> OsString {
    let real = std::env::var_os("PATH").unwrap_or_default();
    let git = ikarita_exec::find_program("git", Some(&real)).expect("git");
    let bin = repo.folder().join("tmp/only-git");
    fs::create_dir_all(&bin).expect("a folder");
    let text = bin.join("git.text");
    fs::write(
        &text,
        format!("#!/bin/sh\nexec '{}' \"$@\"\n", git.display()),
    )
    .expect("a script");
    let status = std::process::Command::new("/bin/cp")
        .arg(&text)
        .arg(bin.join("git"))
        .status()
        .expect("cp runs");
    assert!(status.success());
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).expect("a mode");
    bin.into_os_string()
}

fn both(repo: &TestRepo, env: &[(&str, &OsString)], code: &str, message: &str) {
    for command in ["map", "check"] {
        let text = repo.run_with(&[command], env);
        let json = repo.run_with(&[command, "--json"], env);
        assert_error(&text, &json, code, message);
    }
    assert!(repo.map_folder().is_empty(), "a map file was written");
}

#[test]
fn missing_command() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = only_git(&repo);
    both(
        &repo,
        &[("PATH", &path)],
        "missing-command",
        "the command \"cargo\" is needed for Cargo.toml and was not found. Install Rust from https://rustup.rs, then run the command again.",
    );
    let repo = TestRepo::with_example("go-root-module");
    let path = only_git(&repo);
    both(
        &repo,
        &[("PATH", &path)],
        "missing-command",
        "the command \"go\" is needed for go.mod and was not found. Install Go from https://go.dev/dl, then run the command again.",
    );
}

#[test]
fn broken_manifest() {
    for name in [
        "rust-broken-manifest",
        "go-broken-manifest",
        "wrangler-broken-file",
    ] {
        let repo = TestRepo::with_example(name);
        let expected =
            fs::read_to_string(example(name).join("expected/error.txt")).expect("error.txt");
        let first = expected.lines().next().unwrap_or_default();
        let message = first.strip_prefix("ikarita: ").unwrap_or(first);
        both(&repo, &[], "broken-manifest", message);
    }
}

#[test]
fn command_failed() {
    let repo = TestRepo::with_example("rust-one-crate");
    let bin = only_git(&repo);
    let text = repo.folder().join("tmp/only-git/cargo.text");
    fs::write(&text, "#!/bin/sh\necho 'this is not JSON'\n").expect("a script");
    let target = repo.folder().join("tmp/only-git/cargo");
    let status = std::process::Command::new("/bin/cp")
        .arg(&text)
        .arg(&target)
        .status()
        .expect("cp runs");
    assert!(status.success());
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).expect("a mode");
    both(
        &repo,
        &[("PATH", &bin)],
        "command-failed",
        "\"cargo metadata\" failed in the root of the repository: its output is not valid JSON. Run the command again; if it fails again, run \"cargo metadata\" in that folder to see why.",
    );
}

#[test]
fn nothing_to_map() {
    let repo = TestRepo::new();
    repo.write("README.md", "# Only text\n");
    repo.commit_all();
    both(
        &repo,
        &[],
        "nothing-to-map",
        "found no Cargo.toml, go.mod or Wrangler file in this repository, outside the folders that ikarita skips (testdata, node_modules, target, vendor, and names that start with \".\"). ikarita v0 maps Rust and Go code.",
    );
}

/// Two parts get the same stable name only in the cases of 02d: here a
/// folder name equal to a `script_name` of a Durable Object.
#[test]
fn same_stable_name() {
    let repo = TestRepo::new();
    repo.write(
        "x/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\n",
    );
    repo.write(
        "y/wrangler.toml",
        "[[durable_objects.bindings]]\nname = \"C\"\nclass_name = \"Cart\"\nscript_name = \"x\"\n",
    );
    repo.commit_all();
    both(
        &repo,
        &[],
        "same-stable-name",
        "two parts have the stable name durable-object:Cart@x: x/wrangler.toml:2 and y/wrangler.toml:2. Rename the folder or the file of one of them, then run the command again.",
    );
}

/// A Wrangler file that cannot be read gives `read-failed` (10d), as a
/// Rust file or a Go file does, not `internal`.
#[test]
fn a_wrangler_file_that_cannot_be_read() {
    let repo = TestRepo::with_example("wrangler-all-kinds");
    let path = repo.root.join("wrangler.toml");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("a mode");
    if fs::read(&path).is_ok() {
        super::harness::note("the user can read a file with mode 000 (root)");
        return;
    }
    both(
        &repo,
        &[],
        "read-failed",
        "wrangler.toml cannot be read (Permission denied). Check the file and its permissions, then run the command again.",
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("a mode");
}

/// A Go file that cannot be read gives `read-failed` (10d), not
/// `internal`.
#[test]
fn a_go_file_that_cannot_be_read() {
    let repo = TestRepo::with_example("go-root-module");
    let path = repo.root.join("inventory.go");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("a mode");
    if fs::read(&path).is_ok() {
        super::harness::note("the user can read a file with mode 000 (root)");
        return;
    }
    for command in ["map", "check"] {
        let ran = repo.run(&[command]);
        assert_eq!(ran.code, Some(2), "{}", ran.stderr);
        assert!(
            ran.stderr
                .starts_with("ikarita: inventory.go cannot be read (Permission denied)."),
            "{}",
            ran.stderr
        );
    }
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("a mode");
}
