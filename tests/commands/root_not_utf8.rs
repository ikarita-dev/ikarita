//! A repository whose root path has bytes that are not UTF-8 (second
//! verification of the audit of M1, item 6c). Only Linux allows such a
//! name; macOS refuses it. Each reader reads such a repository.

#![cfg(target_os = "linux")]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;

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
fn a_repository_whose_root_is_not_utf_8_is_mapped() {
    let repo = TestRepo::new();
    let root = repository(
        &repo,
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"v\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub fn f() {}\n"),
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
