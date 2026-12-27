//! The read of many files gives what a read of each one gives.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::Folders;
use crate::folder::{Kind, kind, listed};
use crate::guarded::start_inside;

const PAGE: &str = "---\nx-ikarita-format: \"1\"\n---\n";

/// A folder, removed at the end of the test.
struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Root {
        let name = format!("folders-{name}-{}", std::process::id());
        let root = Root(std::env::temp_dir().join(name));
        let _ = fs::remove_dir_all(&root.0);
        fs::create_dir_all(&root.0).expect("a folder");
        root
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        fs::write(path, text).expect("a file");
    }

    fn link(&self, to: &str, path: &str) {
        symlink(to, self.0.join(path)).expect("a link");
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn one_by_one(root: &Path, paths: &[String]) -> Vec<(String, Kind)> {
    let kinds = paths.iter().map(|path| (path.clone(), kind(root, path)));
    kinds
        .filter_map(|(path, kind)| Some((path, kind?)))
        .collect()
}

#[test]
fn the_list_has_the_kind_that_each_file_has_alone() {
    let root = Root::new("kinds");
    root.write("elsewhere/page.md", PAGE);
    root.write("docs/ikarita/a/deep/page.md", PAGE);
    root.write("docs/ikarita/a/page.md", PAGE);
    root.write("docs/ikarita/a/notes.md", "a person wrote it");
    root.write("docs/ikarita/a/.ikarita-0011.tmp", PAGE);
    root.write(
        "docs/ikarita/large.md",
        &format!("{PAGE}{}", "x".repeat(70_000)),
    );
    root.write("docs/ikarita/nested/page.md", PAGE);
    root.write("docs/ikarita/nested/.git", "gitdir: elsewhere");
    root.write("docs/ikarita/nested/deep/page.md", PAGE);
    root.write("docs/ikarita/z/page.md", PAGE);
    root.link("../../elsewhere", "docs/ikarita/linked");
    root.link("a/page.md", "docs/ikarita/link.md");
    fs::create_dir(root.0.join("docs/ikarita/folder.md")).expect("a folder");
    let names = [
        "a/deep/page.md",
        "a/page.md",
        "a/notes.md",
        "a/.ikarita-0011.tmp",
        "a/gone.md",
        "folder.md",
        "gone/page.md",
        "large.md",
        "link.md",
        "linked/page.md",
        "nested/page.md",
        "nested/deep/page.md",
        "z/page.md",
        // Back in a folder that was left.
        "a/deep/page.md",
        "page.md/page.md",
    ];
    let paths: Vec<String> = names
        .iter()
        .map(|name| format!("docs/ikarita/{name}"))
        .collect();
    let list = listed(&root.0, &paths);
    let kinds: Vec<(String, Kind)> = list
        .iter()
        .map(|file| (file.path.clone(), file.kind))
        .collect();
    assert_eq!(kinds, one_by_one(&root.0, &paths));
    let read: Vec<&str> = list
        .iter()
        .filter(|file| file.bytes.as_deref() == Some(PAGE.as_bytes()))
        .map(|file| file.path.trim_start_matches("docs/ikarita/"))
        .collect();
    let own = ["a/deep/page.md", "a/page.md", "z/page.md", "a/deep/page.md"];
    assert_eq!(read, own);
    // Only the bytes of whole files of the tool are kept.
    assert_eq!(list.iter().filter(|file| file.bytes.is_some()).count(), 4);
}

#[test]
fn a_folder_that_becomes_a_link_between_two_files_shows_nothing_outside() {
    let root = Root::new("swap");
    root.write("outside/one", "precious");
    root.write("outside/two", "precious");
    root.write("inside/a/one", "1");
    root.write("inside/a/two", "2");
    let trusted = root.0.join("inside");
    let mut folders = Folders::new(&trusted);
    assert_eq!(folders.read("a/one", 100).as_deref(), Some(&b"1"[..]));
    fs::rename(trusted.join("a"), trusted.join("b")).expect("a move");
    root.link("../outside", "inside/a");
    // The open folder is still the one that was there.
    assert_eq!(folders.read("a/two", 100).as_deref(), Some(&b"2"[..]));
    assert_eq!(folders.read("b/two", 100).as_deref(), Some(&b"2"[..]));
    // It opens the folder again: now it is a link.
    assert_eq!(folders.read("a/two", 100), None);
    assert_eq!(start_inside(&trusted, "a/two"), None);
}

#[test]
fn a_strange_path_and_a_missing_root_give_nothing() {
    let root = Root::new("strange");
    root.write("a/file", "1");
    let mut folders = Folders::new(&root.0);
    for path in ["", "a", "a/", "../file", "a/../a/file", "a/./file"] {
        assert_eq!(folders.read(path, 100), None, "{path}");
    }
    assert_eq!(folders.read("a/file", 100).as_deref(), Some(&b"1"[..]));
    let mut none = Folders::new(&root.0.join("gone"));
    assert_eq!(none.read("a/file", 100), None);
}
