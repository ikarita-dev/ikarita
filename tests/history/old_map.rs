//! The map of the compared point (13a, "The map of the compared point"):
//! the export of a tree with a filter and with Git LFS, an old tree that
//! cannot be read, and the cleanup of the temporary folders.

use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use ikarita_model::Map;

use crate::harness::{ONE_NAME, example};
use ikarita::code_tree::CodeTree;
use ikarita::commands::map_of_tree_with;

use crate::history::support::{Hist, VERSION, history};

fn expected_map(name: &str) -> Map {
    let text = fs::read_to_string(example(name).join("expected/map.json")).expect("map.json");
    Map::from_json(&text).expect("a map")
}

#[test]
fn the_map_of_a_commit_is_the_map_of_its_tree() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    hist.repo.write("src/lib.rs", "//! Changed.\n");
    hist.commit("2026-11-02T00:00:00Z");
    hist.repo.write("src/lib.rs", "//! Not committed.\n");
    let repository = hist.repository();
    let old = history(&hist, &repository)
        .old_map(&first)
        .expect("the old map");
    assert_eq!(old.map, expected_map("rust-one-crate"));
    assert_eq!(old.contents.len(), old.map.parts.len());
    assert_eq!(hist.temporary_folders(), Vec::<String>::new());
}

#[test]
fn the_export_turns_off_a_filter_of_the_configuration() {
    let hist = Hist::new();
    hist.repo.copy(&example("rust-one-crate").join("repo"));
    hist.repo.write(".gitattributes", "*.rs filter=loud\n");
    hist.commit("2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    // A smudge filter would write the code in capitals.
    hist.repo
        .git(&["config", "filter.loud.smudge", "tr a-z A-Z"]);
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let old = history.old_map(&first).expect("the old map");
    assert_eq!(old.map, expected_map("rust-one-crate"));
    // A required filter that is not `lfs` has no command: no map. (The
    // cache would give the map: it goes first.)
    hist.repo.git(&["config", "filter.loud.required", "true"]);
    fs::remove_dir_all(hist.tool_folder().join("cache")).expect("no cache");
    let error = history.old_map(&first).expect_err("no map");
    assert_eq!(error.code, "git-failed");
    assert!(
        error.message.contains("git checkout-index"),
        "{}",
        error.message
    );
    assert_eq!(hist.temporary_folders(), Vec::<String>::new());
}

#[test]
fn the_export_keeps_the_pointer_file_of_git_lfs() {
    let hist = Hist::new();
    hist.repo.copy(&example("rust-one-crate").join("repo"));
    hist.repo.write(
        ".gitattributes",
        "*.bin filter=lfs diff=lfs merge=lfs -text\n",
    );
    let pointer = "version https://git-lfs.github.com/spec/v1\noid sha256:4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393\nsize 12345\n";
    hist.repo.write("assets/logo.bin", pointer);
    hist.commit("2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    // Git LFS set up, with a smudge program that would use the network,
    // and that fails here; `required` is true, as `git lfs install` sets.
    hist.repo.git(&[
        "config",
        "filter.lfs.smudge",
        "git-lfs-missing smudge -- %f",
    ]);
    hist.repo.git(&[
        "config",
        "filter.lfs.process",
        "git-lfs-missing filter-process",
    ]);
    hist.repo.git(&["config", "filter.lfs.required", "true"]);
    let repository = hist.repository();
    let old = history(&hist, &repository)
        .old_map(&first)
        .expect("the old map");
    // The pointer file is in the tree, with the same hash as the file of
    // the working folder (the `oid` of the pointer, 07a).
    let now = map_of_tree_with(
        &CodeTree::working(&repository),
        std::env::var_os("PATH"),
        VERSION,
    )
    .expect("the map of now")
    .0;
    let krate = old
        .map
        .parts
        .iter()
        .find(|part| part.name.as_str() == "crate:shop-notes");
    assert!(
        krate
            .expect("the crate")
            .files
            .contains(&"assets/logo.bin".to_owned())
    );
    assert_eq!(old.map, now.map);
    assert_eq!(old.contents, now.contents);
}

#[test]
fn a_commit_with_nothing_to_map_gives_an_empty_map() {
    let hist = Hist::new();
    hist.repo.write("README.md", "# Notes\n");
    hist.commit("2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    hist.repo.copy(&example("rust-one-crate").join("repo"));
    hist.commit("2026-11-02T00:00:00Z");
    let repository = hist.repository();
    let old = history(&hist, &repository)
        .old_map(&first)
        .expect("an empty map");
    assert!(old.map.parts.is_empty() && old.map.relations.is_empty());
    assert!(old.contents.is_empty());
    assert!(!hist.tool_folder().join("cache").exists());
}

#[test]
fn an_old_tree_that_cannot_be_read_gives_the_message_and_no_cache() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    for (path, text) in ONE_NAME {
        hist.repo.write(path, text);
    }
    hist.commit("2026-11-01T01:00:00Z");
    let broken = hist.rev("HEAD");
    for path in hist.repo.all_files().keys() {
        if !path.starts_with(".git/") {
            fs::remove_file(hist.root().join(path)).expect("a file");
        }
    }
    hist.repo.copy(&example("rust-one-crate").join("repo"));
    hist.commit("2026-11-02T00:00:00Z");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let error = history.old_map(&broken).expect_err("no map");
    assert_eq!(error.code, "same-stable-name");
    let point = history.compared_point(None).expect("a compared point");
    let words = point.failed_words(&error.message);
    assert!(
        words.starts_with(&format!(
            "No change to show: the map of {} could not be made. ",
            &broken[..7]
        )),
        "{words}"
    );
    let warning = ikarita::messages::compared_map_failed(&broken, &error.message);
    assert_eq!(warning.code, "compared-map-failed");
    assert_eq!(
        warning.message,
        format!(
            "no change to show: the map of {} could not be made. {}",
            &broken[..7],
            error.message
        )
    );
    assert!(!hist.tool_folder().join("cache").exists());
    assert_eq!(hist.temporary_folders(), Vec::<String>::new());
    // A commit that does not exist.
    let missing = format!("{:040x}", 5);
    assert_eq!(
        history.old_map(&missing).expect_err("no map").code,
        "git-failed"
    );
}

/// Sets the modification time of a file or a folder.
fn age(path: &std::path::Path, hours: u64) {
    let time = SystemTime::now() - Duration::from_secs(hours * 3600);
    File::open(path)
        .expect("an entry")
        .set_modified(time)
        .expect("a time");
}

#[test]
fn the_cleanup_deletes_only_old_folders_of_the_tool() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let tmp = hist.tmp();
    let old = tmp.join("ikarita-0123456789abcdef");
    let new = tmp.join("ikarita-fedcba9876543210");
    let other = tmp.join("ikarita-notes");
    let file = tmp.join("ikarita-00112233445566ff");
    for folder in [&old, &new, &other] {
        fs::create_dir_all(folder.join("tree")).expect("a folder");
    }
    fs::write(&file, "x").expect("a file");
    for path in [&old, &other, &file] {
        age(path, 25);
    }
    let repository = hist.repository();
    history(&hist, &repository).remove_old_folders();
    assert!(!old.exists());
    assert!(new.is_dir() && other.is_dir() && file.is_file());
}

#[test]
fn the_old_map_and_the_ages_are_made_at_the_same_time() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    crate::history::ages::change_lib(&hist, "notes.len() + 0");
    hist.commit("2026-11-02T00:00:00Z");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let now = hist.map_now(&repository);
    let status = history.uncommitted().expect("the status");
    let (old, ages) = history.old_map_and_ages(Some(&first), &now, &status, false);
    let old = old.expect("a compared commit").expect("the old map");
    assert_eq!(old.map, expected_map("rust-one-crate"));
    let ages = ages.known();
    assert_eq!(ages.len(), 2);
    let crate_age = crate::history::ages::age_of(&ages, "crate:shop-notes");
    assert_eq!(crate_age.after, Some(1));
    let (none, _) = history.old_map_and_ages(None, &now, &status, true);
    assert!(none.is_none());
}
