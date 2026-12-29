//! The Go reader with no `go` gives the facts that it gives with `go`
//! (05a, "When go cannot answer"), so a computer with an old Go or with
//! none makes the same map as each other one.

mod support {
    use std::path::Path;

    use ikarita_exec::LanguageRunner;
    use ikarita_model::{Facts, FromFiles, Reader, ReaderError, Tree};
    use ikarita_reader_go::GoReader;

    /// The tree of a folder: each regular file.
    pub fn tree(root: &Path) -> Tree {
        let mut files = Vec::new();
        let mut folders = vec![root.to_owned()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).expect("a folder") {
                let entry = entry.expect("an entry");
                if entry.file_type().expect("a type").is_dir() {
                    folders.push(entry.path());
                } else {
                    let path = entry.path();
                    let path = path.strip_prefix(root).expect("inside the root");
                    files.push(path.to_str().expect("UTF-8").to_owned());
                }
            }
        }
        files.sort();
        Tree {
            root: root.to_owned(),
            files,
            submodules: Vec::new(),
        }
    }

    /// The facts with the `go` of this computer, or with none.
    pub fn read(tree: &Tree, with_go: bool) -> Result<Facts, ReaderError> {
        let path = if with_go {
            std::env::var_os("PATH")
        } else {
            None
        };
        let runner = LanguageRunner::with_path(&tree.root, path).expect("a runner");
        GoReader.read(tree, &runner)
    }

    /// Checks that both reads give the same facts, and gives the note.
    pub fn same(root: &Path) -> Vec<FromFiles> {
        let tree = tree(root);
        let with_go = read(&tree, true).expect("the facts with go");
        assert_eq!(with_go.from_files, []);
        let mut alone = read(&tree, false).expect("the facts with no go");
        let note = std::mem::take(&mut alone.from_files);
        // The words of the fault are the ones of `go` when it runs; they are
        // only for the terminal, and the map never has them (D1010).
        for file in alone.unread.iter_mut().zip(&with_go.unread) {
            file.0.reason.clone_from(&file.1.reason);
        }
        assert_eq!(alone, with_go, "{}", root.display());
        note
    }
}

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ikarita_model::{FromFiles, Program};
use support::{read, same, tree};

/// A new folder outside the repository, removed at the end.
struct Temporary(PathBuf);

impl Temporary {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "ikarita-go-from-files-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).expect("a folder");
        Temporary(folder)
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The cases of `go list` (05a, "What these calls do").
const FILES: &[(&str, &str)] = &[
    (
        "go.mod",
        "module example.com/root\n\ngo 1.25\n\nignore (\n\t./web\n\tdist\n)\n",
    ),
    ("a.go", "package root\n"),
    ("a_test.go", "package root_test\n"),
    ("a_darwin.go", "package root\n"),
    ("cmd/x/main.go", "// X.\npackage main\n\nfunc main() {}\n"),
    ("cmd/x/old.go", "// +build ignore\n\npackage main\n"),
    ("cmd/x/new.go", "//go:build !linux\n\npackage main\n"),
    ("cgo/c.go", "package cgo\n\nimport \"C\"\n"),
    ("doc/doc.go", "package documentation\n"),
    ("doc/x.go", "package doc\n"),
    ("only/x_windows.go", "package only\n"),
    ("only/x_windows_test.go", "package only\n"),
    ("tests/x_test.go", "package tests_test\n"),
    ("two/a.go", "package first\n"),
    ("two/b.go", "package second\n"),
    ("a b/x.go", "package ab\n"),
    ("aux/x.go", "package aux\n"),
    ("end./x.go", "package end\n"),
    ("tilde~1/x.go", "package tilde\n"),
    ("tilde~x/x.go", "package tilde\n"),
    ("été/x.go", "package ete\n"),
    ("plus+x/-y/x.go", "package y\n"),
    ("web/x.go", "package web\n"),
    ("sub/dist/x.go", "package dist\n"),
    ("vendor/v/v.go", "package v\n"),
    ("testdata/t.go", "package t\n"),
    ("_x/x.go", "package x\n"),
    ("inner/go.mod", "module example.com/inner\n\ngo 1.22\n"),
    ("inner/x.go", "package inner\n"),
    ("inner/deep/x.go", "package deep\n"),
    ("innermost/x.go", "package innermost\n"),
    ("broken/x.go", "packag broken\n"),
    ("_y.go", "package y\n"),
];

fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }
}

#[test]
fn each_example_gives_the_same_facts_with_and_without_go() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let mut count = 0;
    for entry in std::fs::read_dir(examples).expect("the examples") {
        let folder = entry.expect("an entry").path();
        let repo = folder.join("repo");
        let has_go = tree(&repo)
            .files
            .iter()
            .any(|path| path.ends_with("go.mod"));
        // No `go` answers for the example of a newer Go.
        let answers =
            !folder.ends_with("go-newer-version") && !folder.join("expected/error.txt").exists();
        if has_go && answers {
            same(&repo);
            count += 1;
        }
    }
    assert!(count >= 15, "only {count} examples with Go");
}

#[test]
fn each_case_of_go_list_gives_the_same_facts_with_and_without_go() {
    let folder = Temporary::new();
    write(&folder.0, FILES);
    let note = same(&folder.0);
    let from = |manifest: &str, version: &str| FromFiles {
        manifest: manifest.to_owned(),
        command: Program::Go,
        missing: true,
        version: Some(version.to_owned()),
    };
    assert_eq!(note, [from("go.mod", "1.25"), from("inner/go.mod", "1.22")]);
}

#[test]
fn a_go_mod_for_a_newer_go_is_read_from_the_files() {
    let folder = Temporary::new();
    write(
        &folder.0,
        &[
            ("go.mod", "module example.com/new\n\ngo 1.999.1\n"),
            ("main.go", "package main\n\nfunc main() {}\n"),
        ],
    );
    let facts = read(&tree(&folder.0), true).expect("the facts");
    assert_eq!(facts.parts.len(), 2);
    let [note] = facts.from_files.as_slice() else {
        panic!("one note: {:?}", facts.from_files);
    };
    assert!(!note.missing);
    assert_eq!(note.version.as_deref(), Some("1.999.1"));
}

#[test]
fn a_broken_go_mod_gives_the_same_facts_with_and_without_go() {
    let folder = Temporary::new();
    let text = "module example.com/x\n\nrequirez example.com/y v1.0.0\n";
    write(&folder.0, &[("go.mod", text), ("x.go", "package x\n")]);
    let tree = tree(&folder.0);
    let [with, without] = [true, false].map(|go| read(&tree, go).expect("the facts"));
    assert!(with.parts.is_empty());
    assert_eq!(with.not_looked_for, without.not_looked_for);
    // Only the words for the person come from `go`.
    for facts in [&with, &without] {
        assert_eq!(facts.unread.len(), 1);
        assert_eq!(facts.unread[0].path, "go.mod");
        assert_eq!(facts.unread[0].line, Some(3));
    }
}
