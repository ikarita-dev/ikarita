//! The manifests that `cargo` refuses: each one takes only its own package
//! from the map, and the map says it (D986).

use super::*;

/// An entry: its text, its file and its line.
type Entry = (String, String, Option<u32>);

/// The names of the packages, the entries, and the unread files.
type Made = (Vec<String>, Vec<Entry>, Vec<String>);

fn made(files: &[(&str, &str)]) -> Made {
    let found = Folder::new(files).found();
    let mut names: Vec<String> = found
        .workspaces
        .iter()
        .flat_map(|own| own.packages.iter().map(|package| package.name.clone()))
        .collect();
    names.sort();
    let entries = found.entries.into_iter().map(|entry| {
        let place = entry.place.expect("a place");
        (entry.text, place.path, place.line)
    });
    let unread = found.unread.into_iter().map(|file| file.path).collect();
    (names, entries.collect(), unread)
}

fn entry(text: &str, path: &str, line: Option<u32>) -> Entry {
    (text.to_owned(), path.to_owned(), line)
}

const ROOT: &str =
    "[workspace]\nmembers = [\"a\", \"b\"]\n[workspace.dependencies]\nserde = \"1\"\n";

/// A workspace with the members `a` and `b`, one file changed.
fn workspace(path: &str, text: &str) -> Made {
    let (a, b) = (
        package("a", ""),
        package("b", "[dependencies]\na = { path = \"../a\" }\n"),
    );
    let mut files = vec![
        ("Cargo.toml", ROOT),
        ("a/Cargo.toml", &a),
        ("a/src/lib.rs", ""),
        ("b/Cargo.toml", &b),
        ("b/src/lib.rs", ""),
    ];
    files.retain(|(own, _)| *own != path);
    files.push((path, text));
    made(&files)
}

#[test]
fn a_broken_member_keeps_the_other_ones() {
    let (names, entries, unread) =
        workspace("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \n");
    assert_eq!(names, ["b"]);
    assert_eq!(entries, [entry(UNREADABLE, "a/Cargo.toml", Some(3))]);
    assert_eq!(unread, ["a/Cargo.toml"]);
}

#[test]
fn a_broken_root_keeps_its_members() {
    let (names, entries, unread) = workspace("Cargo.toml", "<<<<<<< HEAD\n[workspace]\n");
    assert_eq!(names, ["a", "b"]);
    assert_eq!(entries, [entry(UNREADABLE, "Cargo.toml", Some(1))]);
    assert_eq!(unread, ["Cargo.toml"]);
}

#[test]
fn a_manifest_with_no_package_says_so() {
    for (text, line) in [
        ("[dependencies]\n", None),
        ("\n[package]\nversion = \"1.0.0\"\n", Some(2)),
        ("[package]\nname = \"a b\"\n", Some(2)),
        ("[package]\nname = 3\n", Some(2)),
    ] {
        let (names, entries, unread) = workspace("a/Cargo.toml", text);
        assert_eq!(names, ["b"], "{text}");
        assert_eq!(entries, [entry(UNREADABLE, "a/Cargo.toml", line)], "{text}");
        assert_eq!(unread, ["a/Cargo.toml"], "{text}");
    }
}

#[test]
fn a_template_is_no_broken_file() {
    let name = "[package]\nname = \"{{project-name}}\"\nversion = \"0.1.0\"\n";
    for text in [name, "[package]\nname = \"a\"\nversion = {{version}}\n"] {
        let (names, entries, unread) = workspace("template/Cargo.toml", text);
        assert_eq!(names, ["a", "b"]);
        assert_eq!(entries, [entry(TEMPLATE, "template/Cargo.toml", None)]);
        assert!(unread.is_empty());
    }
    let conflict = format!("<<<<<<< HEAD\n{name}");
    let (_, entries, unread) = workspace("template/Cargo.toml", &conflict);
    assert_eq!(entries, [entry(UNREADABLE, "template/Cargo.toml", Some(1))]);
    assert_eq!(unread, ["template/Cargo.toml"]);
}

#[test]
fn what_only_a_toolchain_refuses_changes_nothing() {
    let nightly = "cargo-features = [\"panic-immediate-abort\"]\n";
    for text in [
        format!("{nightly}{}", package("a", "")),
        package("a", "").replace("2021", "2099"),
        package("a", "rust-version = \"1.999\"\n"),
    ] {
        let (names, entries, unread) = workspace("a/Cargo.toml", &text);
        assert_eq!(names, ["a", "b"], "{text}");
        assert!(entries.is_empty() && unread.is_empty(), "{text}");
    }
}

#[test]
fn a_member_or_a_dependency_that_is_not_there() {
    let root = "[workspace]\nmembers = [\n  \"a\",\n  \"b\",\n  \"gone\",\n]\n";
    let (names, entries, _) = workspace("Cargo.toml", root);
    assert_eq!(names, ["a", "b"]);
    assert_eq!(entries, [entry(NO_MEMBER, "Cargo.toml", Some(5))]);

    let own = package(
        "b",
        "[dependencies]\na = { path = \"../gone\" }\nout = { path = \"../../out\" }\n",
    );
    let (names, entries, unread) = workspace("b/Cargo.toml", &own);
    assert_eq!(names, ["a", "b"]);
    assert_eq!(entries, [entry(NO_FOLDER, "b/Cargo.toml", Some(6))]);
    assert!(unread.is_empty());
}

#[test]
fn a_package_whose_workspace_is_not_there_or_does_not_name_it() {
    let own = package("c", "workspace = \"../../out\"\n");
    let (names, entries, _) = workspace("c/Cargo.toml", &own);
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(entries, [entry(NO_WORKSPACE, "c/Cargo.toml", None)]);

    let (names, entries, unread) = workspace("c/Cargo.toml", &package("c", ""));
    assert_eq!(names, ["a", "b"]);
    assert_eq!(entries, [entry(NOT_INCLUDED, "c/Cargo.toml", None)]);
    assert!(unread.is_empty());
}

#[test]
fn a_file_that_git_ignores_is_no_target() {
    let folder = Folder::new(&[
        ("Cargo.toml", &package("p", "")),
        ("src/main.rs", ""),
        ("src/bin/mine.rs", ""),
    ]);
    let files = BTreeSet::from(["Cargo.toml".to_owned(), "src/main.rs".to_owned()]);
    let read = |path: &str| std::fs::read_to_string(folder.0.join(path)).ok();
    let candidates = ["Cargo.toml".to_owned()];
    let found = workspaces(&Paths::new(&folder.0, &files), &candidates, &read);
    let names: Vec<&str> = found.workspaces[0].packages[0]
        .targets
        .iter()
        .map(|target| target.name.as_str())
        .collect();
    assert_eq!(names, ["p"]);
}
