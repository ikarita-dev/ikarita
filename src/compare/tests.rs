//! The plan of `map` with the safety rule, and the groups of `check`
//! (09a), on a folder of the disk.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ikarita_core::MapFile;

use super::{Action, Group, Plan, groups, plan};
use crate::folder::{FolderFile, OnDisk, listed};
use crate::messages::Blocked;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Root(PathBuf);

impl Root {
    fn new() -> Root {
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("compare-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder");
        Root(path)
    }

    fn write(&self, path: &str, text: &str) {
        let full = self.0.join(path);
        fs::create_dir_all(full.parent().expect("a parent")).expect("a folder");
        fs::write(full, text).expect("a file");
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PAGE: &str = "---\ntype: Part\nx-ikarita-format: \"1\"\n---\nold\n";

fn file(path: &str, text: &str) -> MapFile {
    MapFile {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }
}

fn paths(root: &Path) -> Vec<String> {
    let mut all = Vec::new();
    let mut folders = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in fs::read_dir(folder).expect("a folder") {
            let entry = entry.expect("an entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{prefix}{name}");
            if entry.file_type().expect("a type").is_dir() {
                folders.push((entry.path(), format!("{path}/")));
            } else {
                all.push(path);
            }
        }
    }
    all.sort();
    all
}

fn plan_of(root: &Root, files: &[MapFile]) -> Result<Plan, Blocked> {
    let listed = listed(&root.0, &paths(&root.0));
    plan(&root.0, files, &listed, &OnDisk::default(), &[])
}

#[test]
fn each_action_of_the_plan() {
    let root = Root::new();
    let same = format!("{PAGE}same\n");
    root.write("docs/ikarita/README.md", &same);
    root.write("docs/ikarita/changed.md", PAGE);
    root.write("docs/ikarita/crate/old.md", PAGE);
    root.write("docs/ikarita/.ikarita-0011.tmp", "left");
    root.write("docs/ikarita/notes.txt", "a person wrote it");
    let files = [
        file("README.md", &same),
        file("changed.md", "new bytes"),
        file("go-module/new.md", "x"),
    ];
    let made = plan_of(&root, &files).expect("a plan");
    let actions: Vec<(&str, Action)> = made
        .actions
        .iter()
        .map(|(path, action)| (path.as_str(), *action))
        .collect();
    assert_eq!(
        actions,
        [
            ("docs/ikarita/.ikarita-0011.tmp", Action::Deleted),
            ("docs/ikarita/README.md", Action::Unchanged),
            ("docs/ikarita/changed.md", Action::Changed),
            ("docs/ikarita/crate/old.md", Action::Deleted),
            ("docs/ikarita/go-module/new.md", Action::New),
        ]
    );
    let writes: Vec<&str> = made.writes.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        writes,
        ["docs/ikarita/changed.md", "docs/ikarita/go-module/new.md"]
    );
    assert_eq!(made.foreign, ["docs/ikarita/notes.txt"]);
}

#[test]
fn the_safety_rule_blocks_before_any_write() {
    let files = [file("README.md", "x"), file("crate/a.md", "x")];
    let root = Root::new();
    root.write("docs/ikarita/README.md", "a person wrote it");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::Foreign("docs/ikarita/README.md".to_owned()))
    );
    let root = Root::new();
    root.write("docs/ikarita/crate", PAGE);
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::File("docs/ikarita/crate".to_owned()))
    );
    let root = Root::new();
    fs::create_dir_all(root.0.join("docs/ikarita/crate/a.md")).expect("a folder");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::Folder("docs/ikarita/crate/a.md".to_owned()))
    );
    let root = Root::new();
    root.write("docs/ikarita/target.md", PAGE);
    symlink("target.md", root.0.join("docs/ikarita/README.md")).expect("a link");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::Foreign("docs/ikarita/README.md".to_owned()))
    );
    let root = Root::new();
    root.write("docs/ikarita", "a file");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::NotAFolder("docs/ikarita".to_owned()))
    );
    let root = Root::new();
    fs::create_dir_all(root.0.join("elsewhere")).expect("a folder");
    fs::create_dir_all(root.0.join("docs")).expect("a folder");
    symlink("../elsewhere", root.0.join("docs/ikarita")).expect("a link");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::Link("docs/ikarita".to_owned()))
    );
    let root = Root::new();
    fs::create_dir_all(root.0.join("elsewhere")).expect("a folder");
    symlink("elsewhere", root.0.join("docs")).expect("a link");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::Link("docs".to_owned()))
    );
    let root = Root::new();
    root.write("docs", "a file");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::NotAFolder("docs".to_owned()))
    );
    let root = Root::new();
    root.write("elsewhere/a.md", PAGE);
    fs::create_dir_all(root.0.join("docs/ikarita")).expect("a folder");
    symlink("../../elsewhere", root.0.join("docs/ikarita/crate")).expect("a link");
    assert_eq!(
        plan_of(&root, &files),
        Err(Blocked::LinkFolder("docs/ikarita/crate".to_owned()))
    );
}

#[test]
fn each_group_of_check() {
    let root = Root::new();
    root.write("docs/ikarita/README.md", PAGE);
    root.write("docs/ikarita/same.md", PAGE);
    root.write("docs/ikarita/different.md", PAGE);
    root.write("docs/ikarita/extra.md", PAGE);
    root.write("docs/ikarita/.ikarita-1.tmp", "left");
    root.write("docs/ikarita/notes.txt", "a person wrote it");
    root.write("docs/ikarita/foreign.md", "a person wrote it");
    let listed = listed(&root.0, &paths(&root.0));
    let files = [
        file("README.md", PAGE),
        file("same.md", PAGE),
        file("different.md", "new"),
        file("missing.md", "new"),
        file("foreign.md", PAGE),
    ];
    let readme = vec!["docs/ikarita/README.md".to_owned()];
    let (found, same) = groups(&root.0, &files, &listed, &readme);
    let found: Vec<(&str, Group)> = found
        .iter()
        .map(|(path, group)| (path.as_str(), *group))
        .collect();
    assert_eq!(
        found,
        [
            ("docs/ikarita/.ikarita-1.tmp", Group::Extra),
            ("docs/ikarita/README.md", Group::Different),
            ("docs/ikarita/different.md", Group::Different),
            ("docs/ikarita/extra.md", Group::Extra),
            ("docs/ikarita/foreign.md", Group::Foreign),
            ("docs/ikarita/missing.md", Group::Missing),
            ("docs/ikarita/notes.txt", Group::Foreign),
        ]
    );
    assert_eq!(same, 1);
}

#[test]
fn only_the_files_of_the_tree_count_for_check() {
    let root = Root::new();
    root.write("docs/ikarita/README.md", PAGE);
    let listed: Vec<FolderFile> = Vec::new();
    let (found, same) = groups(&root.0, &[file("README.md", PAGE)], &listed, &[]);
    assert_eq!(
        found,
        [("docs/ikarita/README.md".to_owned(), Group::Missing)]
    );
    assert_eq!(same, 0);
}

#[test]
fn a_file_that_a_person_wrote_after_the_list_is_not_overwritten() {
    let root = Root::new();
    root.write("docs/ikarita/a.md", PAGE);
    let listed = listed(&root.0, &paths(&root.0));
    root.write("docs/ikarita/a.md", "a person wrote it");
    let files = [file("a.md", "new bytes")];
    assert_eq!(
        plan(&root.0, &files, &listed, &OnDisk::default(), &[]),
        Err(Blocked::Foreign("docs/ikarita/a.md".to_owned()))
    );
}
