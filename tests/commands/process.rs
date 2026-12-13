//! What the process of the tool gets: the variables of git (a hook gives
//! `GIT_INDEX_FILE`, 11a), a current folder that was deleted, and a
//! closed standard output.

use std::ffi::OsString;
use std::process::Command;

use serde_json::Value;

use super::harness::{BINARY, TestRepo, ran};
use super::messages::assert_error;

/// The names of the parts of `map --json --dry-run`.
fn parts(ran: &super::harness::Ran) -> Vec<String> {
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    document["map"]["data"]["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .filter_map(|part| part["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_git_index_file_given_to_the_tool_is_used() {
    let repo = TestRepo::with_example("rust-one-crate");
    // A crate that only another index has: git ignores its folder, so the
    // working folder of the real index does not list it.
    repo.write(".gitignore", "extra/\n");
    repo.write(
        "extra/Cargo.toml",
        "[package]\nname = \"shop-extra\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("extra/src/lib.rs", "//! More of the shop.\n");
    repo.commit_all();
    let index = repo.folder().join("tmp/other-index");
    let index_value = index.clone().into_os_string();
    repo.git(&["read-tree", "HEAD"]);
    let output = Command::new("git")
        .env("GIT_INDEX_FILE", &index)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .arg("-C")
        .arg(&repo.root)
        .args(["add", "-f", "."])
        .output()
        .expect("git runs");
    assert!(output.status.success());
    let without = repo.run(&["map", "--json", "--dry-run"]);
    assert!(!parts(&without).contains(&"crate:shop-extra".to_owned()));
    let with = repo.run_with(
        &["map", "--json", "--dry-run"],
        &[("GIT_INDEX_FILE", &index_value)],
    );
    assert_eq!(with.code, Some(0), "{}", with.stderr);
    assert!(parts(&with).contains(&"crate:shop-extra".to_owned()));
}

/// Runs the binary in a folder that a shell deletes just before.
fn in_a_deleted_folder(repo: &TestRepo, args: &str) -> super::harness::Ran {
    let base = repo.command(&[]);
    let script = format!("mkdir gone && cd gone && rmdir ../gone && exec '{BINARY}' {args}");
    let output = Command::new("/bin/sh")
        .arg("-c")
        .arg(&script)
        .env_clear()
        .envs(
            base.get_envs()
                .filter_map(|(key, value)| Some((key.to_owned(), value?.to_owned()))),
        )
        .current_dir(&repo.root)
        .output()
        .expect("sh runs");
    ran(output)
}

#[test]
fn a_current_folder_that_was_deleted_is_not_a_repository() {
    let repo = TestRepo::with_example("rust-one-crate");
    for command in ["map", "check"] {
        assert_error(
            &in_a_deleted_folder(&repo, command),
            &in_a_deleted_folder(&repo, &format!("{command} --json")),
            "not-a-repository",
            "the current folder is not inside the working folder of a git repository. Run the command inside the repository to map.",
        );
    }
}

#[test]
fn a_closed_standard_output_at_the_start_gives_exit_2() {
    let repo = TestRepo::with_example("rust-one-crate");
    for args in ["map", "check", "--version", "map --dry-run --json"] {
        let path: OsString = std::env::var_os("PATH").unwrap_or_default();
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("exec '{BINARY}' {args} >&-"))
            .env("PATH", path)
            .current_dir(&repo.root)
            .output()
            .expect("sh runs");
        let result = ran(output);
        assert_eq!(result.code, Some(2), "{args}");
        assert_eq!(result.stderr, "", "{args}");
    }
    assert!(
        repo.map_folder().is_empty(),
        "the tool wrote with no standard output"
    );
}
