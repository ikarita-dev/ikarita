//! A repository whose root path has bytes that are not UTF-8 (second
//! verification of the audit of M1, item 6c). Only Linux allows such a
//! name; macOS refuses it. `cargo` takes only UTF-8 arguments, so the Rust
//! reader cannot read such a repository: the tool says so, and never gives
//! `internal`. The Go and Wrangler readers read it.

#![cfg(target_os = "linux")]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use super::harness::{Ran, TestRepo, ran};

/// A git repository in `bad<0xFF>root/` of the folder of the test, with
/// the files, added to the index.
fn repository(repo: &TestRepo, files: &[(&str, &str)]) -> PathBuf {
    let root = repo.folder().join(OsStr::from_bytes(b"bad\xffroot"));
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        fs::write(path, text).expect("a file");
    }
    for args in [&["init", "-q"][..], &["add", "-A"]] {
        let done = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(
            done.status.success(),
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
    }
    root
}

fn run_in(repo: &TestRepo, root: &PathBuf, args: &[&str]) -> Ran {
    let mut command = repo.command(args);
    command.current_dir(root);
    ran(command.output().expect("the binary runs"))
}

#[test]
fn a_rust_repository_whose_root_is_not_utf_8_is_named() {
    let repo = TestRepo::new();
    let root = repository(
        &repo,
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"v\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub fn f() {}\n"),
        ],
    );
    let message = "the path of the repository is not valid UTF-8, and \"cargo metadata\" \
                   takes only UTF-8 paths. Move the repository to a path that is valid UTF-8, \
                   then run the command again.";
    for command in ["map", "check"] {
        let text = run_in(&repo, &root, &[command]);
        assert_eq!(text.code, Some(2), "{}", text.stderr);
        assert_eq!(text.stderr, format!("ikarita: {message}\n"));
        let json = run_in(&repo, &root, &[command, "--json"]);
        let document: Value = serde_json::from_str(&json.stdout).expect("JSON");
        assert_eq!(document["error"]["code"], "root-not-utf8");
        assert_eq!(document["error"]["message"], message);
    }
}

#[test]
fn a_go_and_wrangler_repository_whose_root_is_not_utf_8_is_mapped() {
    let repo = TestRepo::new();
    let root = repository(
        &repo,
        &[
            ("go.mod", "module example.com/g\n\ngo 1.22\n"),
            ("g.go", "package g\n\nfunc F() {}\n"),
            (
                "w/wrangler.toml",
                "name = \"w\"\n[[kv_namespaces]]\nbinding = \"K\"\nid = \"1\"\n",
            ),
        ],
    );
    let ran = run_in(&repo, &root, &["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let ran = run_in(&repo, &root, &["check"]);
    // The new map is not in the index yet, but git lists it.
    assert_eq!(ran.code, Some(0), "{}{}", ran.stdout, ran.stderr);
}
