//! A clone brings symbolic links in its working folder (09a, 11b): no
//! command writes, moves or deletes a file outside of it through one.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::support::Fresh;
use crate::harness::files;

/// A folder outside of the repository with files of the person.
fn outside(fresh: &Fresh) -> PathBuf {
    let folder = fresh.repo.folder().join("outside");
    fs::create_dir_all(folder.join("empty")).expect("a folder");
    fs::write(folder.join("pre-commit"), "#!/bin/sh\n").expect("a file");
    folder
}

fn seen(folder: &Path) -> (BTreeMap<String, Vec<u8>>, bool) {
    (files(folder), folder.join("empty").is_dir())
}

fn link(fresh: &Fresh, target: &Path, path: &str) {
    let path = fresh.root().join(path);
    fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
    symlink(target, path).expect("a link");
}

/// `core.hooksPath` names a folder of the repository, which is a link: it is
/// not the shared folder of the person.
#[test]
fn hooks_writes_nothing_through_a_folder_of_the_repository() {
    for value in [
        "hooks-of-us",
        "./hooks-of-us/",
        "src/../hooks-of-us",
        "ABSOLUTE",
    ] {
        let fresh = Fresh::new();
        let outside = outside(&fresh);
        let before = seen(&outside);
        link(&fresh, &outside, "hooks-of-us");
        let absolute = fresh.root().join("hooks-of-us");
        let absolute = absolute.to_string_lossy();
        let value = if value == "ABSOLUTE" {
            &*absolute
        } else {
            value
        };
        fresh.git(&["config", "core.hooksPath", value]);
        let ran = fresh.tool(&["hooks"]);
        assert_eq!(ran.code, Some(1), "{value}: {ran:?}");
        assert!(ran.stderr.contains("ikarita hook pre-commit"), "{ran:?}");
        assert_eq!(fresh.tool(&["map"]).code, Some(0));
        assert_eq!(seen(&outside), before, "{value}");
    }
}

/// In a linked worktree, the folder of the main one is of the repository too.
#[test]
fn hooks_in_a_linked_worktree_knows_the_folder_of_the_main_one() {
    let fresh = Fresh::new();
    let outside = outside(&fresh);
    let before = seen(&outside);
    link(&fresh, &outside, "hooks-of-us");
    let value = fresh.root().join("hooks-of-us");
    fresh.git(&["config", "core.hooksPath", &value.to_string_lossy()]);
    let other = fresh.repo.folder().join("other");
    fresh.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        &other.to_string_lossy(),
    ]);
    let ran = fresh.tool_in(&other, &["hooks"], &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert_eq!(seen(&outside), before);
}

/// The person linked a folder outside of the repository: it still works.
#[test]
fn hooks_writes_into_a_shared_folder_that_the_person_linked() {
    let fresh = Fresh::new();
    let outside = outside(&fresh);
    let shared = fresh.repo.folder().join("shared");
    symlink(&outside, &shared).expect("a link");
    fresh.git(&["config", "core.hooksPath", &shared.to_string_lossy()]);
    let ran = fresh.tool(&["hooks"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(outside.join("before-ikarita/pre-commit").is_file());
    assert!(outside.join("post-merge").is_file());
}

/// A release writes the CI files with `comment --on` and `map`.
#[test]
fn the_ci_files_are_not_written_through_a_link() {
    for place in [
        ".github",
        ".github/workflows",
        ".github/workflows/ikarita-comment.yml",
        ".github/workflows/ikarita.yml",
    ] {
        for there in [true, false] {
            let fresh = Fresh::bare();
            let outside = outside(&fresh);
            let before = seen(&outside);
            let target = match (there, place.ends_with(".yml")) {
                (false, _) => outside.join("not-there"),
                (true, true) => outside.join("pre-commit"),
                (true, false) => outside.clone(),
            };
            link(&fresh, &target, place);
            fresh.git(&["remote", "add", "origin", "https://github.com/example/shop"]);
            let ran = fresh.tool(&["map"]);
            assert_eq!(ran.code, Some(0), "{ran:?}");
            let ran = fresh.tool(&["comment", "--on"]);
            assert!(!ran.stderr.contains("not a release"), "{ran:?}");
            let other = place.ends_with("ikarita.yml");
            assert_eq!(ran.code == Some(0), other, "{place}: {ran:?}");
            assert_eq!(seen(&outside), before, "{place}");
        }
    }
}

/// A merge brings a link in place of a page, with a conflict.
#[test]
fn a_merge_with_a_conflict_writes_through_no_link() {
    for place in ["docs/ikarita/README.md", "docs/ikarita/crate", "docs"] {
        let fresh = Fresh::new();
        let outside = outside(&fresh);
        fresh.git(&["checkout", "-q", "-b", "side"]);
        let path = fresh.root().join(place);
        if path.is_dir() {
            fs::rename(&path, fresh.repo.folder().join("old")).expect("a rename");
        } else {
            fs::remove_file(&path).expect("a delete");
        }
        link(&fresh, &outside, place);
        fresh.git(&["add", "-A"]);
        fresh.git(&["commit", "-q", "--no-verify", "-m", "side"]);
        let before = seen(&outside);
        fresh.git(&["checkout", "-q", "main"]);
        fresh.add_module("alpha");
        fresh.commit("alpha");
        let ran = fresh.git_ran(&["merge", "--no-edit", "side"]);
        assert_ne!(ran.code, Some(0), "{place}: {ran:?}");
        for args in [&["map"][..], &["check"], &["hooks"], &["map"]] {
            let _ = fresh.tool(args);
        }
        let _ = fresh.git_ran(&["commit", "-q", "-a", "-m", "the merge"]);
        assert_eq!(seen(&outside), before, "{place}");
    }
}
