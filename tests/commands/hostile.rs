//! The commands in a repository that somebody else made (13a, 03a): no
//! program that it names starts, no symbolic link leads out of it, and no
//! huge file is read whole.

use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::Command;

use super::harness::{Ran, TestRepo, path_without_tool, ran};
use super::served::{ask, place_of, start, stop};

const MANIFEST: &str = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn demo() -> TestRepo {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", MANIFEST);
    repo.write("src/main.rs", "//! The demo.\nfn main() {}\n");
    repo.commit_all();
    repo
}

/// The command with no setting of git in the environment, which would win
/// over the one of the repository.
fn run(repo: &TestRepo, args: &[&str]) -> Ran {
    let mut command = repo.command(args);
    command.env_remove("GIT_CONFIG_COUNT");
    ran(command.output().expect("the binary runs"))
}

/// A file of the size that uses no place on the disk, after its text.
fn sparse(repo: &TestRepo, path: &str, text: &str, size: u64) {
    repo.write(path, text);
    let file = File::options()
        .write(true)
        .open(repo.root.join(path))
        .expect("a file");
    file.set_len(size).expect("a size");
}

#[test]
fn a_command_that_reads_starts_no_program_of_the_repository() {
    let repo = demo();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.write(".gitattributes", "*.rs filter=a=b\n");
    repo.commit_all();
    let marks = repo.folder().join("marks");
    fs::create_dir(&marks).expect("a folder");
    let mark = |name: &str| format!("touch '{}'", marks.join(name).display());
    let config = |key: &str, value: &str| {
        repo.git(&["config", key, value]);
    };
    config("filter.a=b.clean", &format!("{}; cat", mark("filter")));
    config("core.fsmonitor", &format!("{}; false", mark("monitor")));
    let hook = repo.root.join(".git/hooks/post-index-change");
    fs::create_dir_all(hook.parent().expect("a folder")).expect("a folder");
    fs::write(&hook, format!("#!/bin/sh\n{}\n", mark("hook"))).expect("a hook");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("a mode");
    repo.write("src/main.rs", "//! The demo, changed.\nfn main() {}\n");
    let seen = || -> Vec<String> {
        let entries = fs::read_dir(&marks).expect("a folder").flatten();
        let mut names: Vec<String> = entries
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        for name in &names {
            fs::remove_file(marks.join(name)).expect("a mark");
        }
        names.sort();
        names
    };
    seen();
    // The traps work.
    let index = repo.folder().join("index");
    for args in [&["read-tree", "HEAD"][..], &["diff"]] {
        let done = Command::new("git")
            .env("PATH", path_without_tool())
            .env("GIT_INDEX_FILE", &index)
            .current_dir(&repo.root)
            .args(args)
            .output();
        done.expect("git runs");
    }
    assert_eq!(seen(), ["filter", "hook", "monitor"]);

    let page = repo.folder().join("page.html");
    let page = page.to_str().expect("a path");
    for args in [
        &["check"][..],
        &["check", "--base", "HEAD"],
        &["map", "--dry-run"],
        &["comment", "--since", "HEAD"],
        &["describe", "--stale"],
        &["open", "--out", page, "--since", "HEAD"],
        &["map"],
    ] {
        let ran = run(&repo, args);
        assert!(matches!(ran.code, Some(0 | 1)), "{args:?}: {}", ran.stderr);
        assert_eq!(seen(), Vec::<String>::new(), "{args:?}");
    }
}

#[test]
fn a_settings_file_that_is_a_link_or_huge_is_not_read() {
    let repo = demo();
    let outside = repo.folder().join("outside.toml");
    fs::write(&outside, "[private-name]\nkey = 1\n").expect("a file");
    symlink(&outside, repo.root.join("ikarita.toml")).expect("a link");
    for command in ["check", "map"] {
        let ran = repo.run(&[command]);
        assert_eq!(ran.code, Some(2), "{}", ran.stderr);
        assert!(!ran.stderr.contains("private-name"), "{}", ran.stderr);
        let words = "ikarita.toml: cannot read it: it is a symbolic link. Repair the file";
        assert!(ran.stderr.contains(words), "{}", ran.stderr);
    }
    fs::remove_file(repo.root.join("ikarita.toml")).expect("no link");
    sparse(&repo, "ikarita.toml", "", 200_000_000);
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(2));
    let words = "cannot read it: it is larger than 16000000 bytes (16 MB)";
    assert!(ran.stderr.contains(words), "{}", ran.stderr);
}

/// The page opens, and Save says why it cannot write.
#[test]
fn a_description_file_that_is_a_link_is_not_read_by_the_page() {
    let repo = demo();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let outside = repo.folder().join("outside.toml");
    fs::write(&outside, "secret = 1\n").expect("a file");
    let folder = repo.root.join("docs/ikarita/descriptions/crate");
    fs::create_dir_all(&folder).expect("a folder");
    symlink(&outside, folder.join("demo.toml")).expect("a link");
    repo.commit_all();
    let (child, first, _) = start(&repo, &["open"], &[]);
    let (port, own) = place_of(&first);
    let host = format!("127.0.0.1:{port}");
    let page = ask(
        &port,
        &format!("GET {own} HTTP/1.1\r\nHost: {host}\r\n\r\n"),
    );
    assert!(
        page.contains("[\"docs/ikarita/descriptions/crate/demo.toml\",\"not-readable\",false]"),
        "{}",
        &page[..200.min(page.len())]
    );
    let words = "name=\"ikarita-key\" content=\"";
    let key_at = page.find(words).expect("the key") + words.len();
    let key = &page[key_at..key_at + 64];
    let body = r#"{"part":"crate:demo","text":"The demo.","base":"not-readable"}"#;
    let saved = ask(
        &port,
        &format!(
            "POST /description HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nX-Ikarita-Key: {key}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ),
    );
    assert!(saved.contains("it is a symbolic link"), "{saved}");
    let text = fs::read_to_string(&outside).expect("a file");
    assert_eq!(text, "secret = 1\n");
    assert_eq!(stop(child), Some(0));
}

/// A manifest that is right but huge is not on the map, with its reason; a
/// huge file in the map folder is no file of the tool.
#[test]
fn a_huge_manifest_is_named_and_not_read() {
    let repo = demo();
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let comment = |sign: &str| format!("\n{sign}{}\n", " ".repeat(10_000_000));
    repo.write("big/Cargo.toml", &format!("{MANIFEST}{}", comment("#")));
    repo.write("big/src/main.rs", "fn main() {}\n");
    let module = format!("module example.com/m\n\ngo 1.24\n{}", comment("//"));
    repo.write("m/go.mod", &module);
    repo.write("m/main.go", "package main\n\nfunc main() {}\n");
    let ran = repo.run(&["map", "--dry-run"]);
    let too_large = "(it is larger than 10000000 bytes (10 MB))";
    for file in ["big/Cargo.toml", "m/go.mod"] {
        let words = format!("cannot read {file} {too_large}");
        assert!(ran.stderr.contains(&words), "{file}: {}", ran.stderr);
    }
    let header = "---\ntype: Page\n";
    sparse(&repo, "docs/ikarita/big.md", header, 200_000_000);
    let ran = repo.run(&["check"]);
    assert!(matches!(ran.code, Some(1)), "{}", ran.stderr);
}

/// Git does not follow a folder that is a link now, and the map does not
/// have the files behind it.
#[test]
fn a_file_behind_a_linked_folder_is_not_on_the_map() {
    let repo = demo();
    repo.write("src/pay/mod.rs", "//! Pays.\npub fn pay() {}\n");
    repo.write("src/main.rs", "//! The demo.\nmod pay;\nfn main() {}\n");
    repo.commit_all();
    let outside = repo.folder().join("outside");
    fs::rename(repo.root.join("src/pay"), &outside).expect("a move");
    fs::write(outside.join("mod.rs"), "//! A private text.\n").expect("a file");
    symlink(&outside, repo.root.join("src/pay")).expect("a link");
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(!ran.stdout.contains("private text"), "{}", ran.stdout);
}

/// Git gives the paths of an index as they are, also one that git never
/// writes: a file outside of the repository is not read, and the map is there.
#[test]
fn a_path_of_the_index_that_leaves_the_repository_is_not_read() {
    for absolute in [false, true] {
        let repo = demo();
        let outside = repo.folder().join("outside");
        let there = if absolute {
            outside.to_string_lossy().into_owned()
        } else {
            "../outside".to_owned()
        };
        // A name of the same length and at the same place of the order, so
        // only the bytes of the name change.
        let inside = "#".repeat(there.len());
        repo.write(
            &format!("{inside}/Cargo.toml"),
            &MANIFEST.replace("demo", "secret"),
        );
        repo.write(&format!("{inside}/src/lib.rs"), "//! A private text.\n");
        repo.commit_all();
        fs::rename(repo.root.join(&inside), &outside).expect("a move");
        let index = repo.root.join(".git/index");
        let mut bytes = fs::read(&index).expect("the index");
        let wanted = inside.as_bytes();
        while let Some(at) = bytes
            .windows(wanted.len())
            .position(|found| found == wanted)
        {
            bytes[at..at + wanted.len()].copy_from_slice(there.as_bytes());
        }
        fs::write(&index, bytes).expect("the index");
        let listed = repo.git(&["ls-files"]);
        assert!(listed.contains("outside/src/lib.rs"), "{listed}");
        let page = repo.folder().join("page.html");
        let page = page.to_str().expect("a path");
        let index = index.into_os_string();
        for args in [
            &["map", "--json"][..],
            &["check"],
            &["open", "--out", page],
            &["hook", "pre-commit"],
        ] {
            let ran = repo.run_with(args, &[("GIT_INDEX_FILE", &index)]);
            assert_eq!(ran.code, Some(0), "{args:?}: {}", ran.stderr);
            let all = format!("{}{}", ran.stdout, ran.stderr);
            assert!(!all.contains("private text"), "{args:?}: {all}");
            assert!(!all.contains("was not updated"), "{args:?}: {all}");
        }
        let page = fs::read_to_string(page).expect("the page");
        assert!(!page.contains("private text") && !page.contains("crate:secret"));
        assert_eq!(files_of(&outside), ["Cargo.toml", "src/lib.rs"]);
    }
}

fn files_of(folder: &std::path::Path) -> Vec<String> {
    super::harness::files(folder).into_keys().collect()
}
