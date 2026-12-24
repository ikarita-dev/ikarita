use super::{
    FolderCall, FolderFacts, FolderUse, SERVED_NOT_HERE, SERVED_WITH_CODE, TWO_FOLDERS,
    folder_facts, whole_folder,
};
use crate::stable_name::StableName;

const TREE: [&str; 17] = [
    "README.md",
    "app/.hidden/a.md",
    "app/data/a.json",
    "app/mail/a.hbs",
    "app/migrations/1.md",
    "app/mixed/a.hbs",
    "app/mixed/a.json",
    "app/site/index.html",
    "app/sql/b.txt",
    "app/style/a.css",
    "app/text/a.md",
    "app/views/a.html",
    "data/a.json",
    "notes/a.md",
    "queries/a.txt",
    "tests/a.md",
    "tmpl.gohtml",
];

fn call(starts: &[&str], path: &str, used: FolderUse) -> FolderCall {
    FolderCall {
        from: StableName::from_text("module:a"),
        file: "app/main.rs".to_owned(),
        line: 7,
        starts: starts.iter().map(|start| (*start).to_owned()).collect(),
        path: path.to_owned(),
        open: false,
        used,
    }
}

fn facts(calls: &[FolderCall]) -> FolderFacts {
    let files: Vec<String> = TREE.iter().map(|path| (*path).to_owned()).collect();
    folder_facts(&files, calls)
}

fn reads(found: &FolderFacts) -> Vec<&str> {
    found.reads.iter().map(|read| read.path.as_str()).collect()
}

fn served(found: &FolderFacts) -> Vec<(&str, Option<&str>)> {
    let list = found.served.iter();
    list.map(|s| (s.to_path.as_str(), s.served_at.as_deref()))
        .collect()
}

fn entries(found: &FolderFacts) -> Vec<&str> {
    found
        .entries
        .iter()
        .map(|entry| entry.text.as_str())
        .collect()
}

#[test]
fn the_one_start_that_fits_gives_the_path() {
    let found = facts(&[call(&[".", "app"], "text/a.md", FolderUse::Read)]);
    assert_eq!(reads(&found), ["app/text/a.md"]);
    let found = facts(&[call(&[".", "app"], "notes", FolderUse::Read)]);
    assert_eq!(reads(&found), ["notes"]);
    let found = facts(&[call(&["app"], "../notes", FolderUse::Read)]);
    assert_eq!(reads(&found), ["notes"]);
}

#[test]
fn two_places_give_an_entry_and_no_folder() {
    let found = facts(&[call(&[".", "app"], "data", FolderUse::Read)]);
    assert_eq!(
        (reads(&found), entries(&found)),
        (vec![], vec![TWO_FOLDERS])
    );
    let at = found.entries[0].place.clone().unwrap();
    assert_eq!((at.path.as_str(), at.line), ("app/main.rs", Some(7)));
    // The same folder from two starts is one place.
    let found = facts(&[call(&[".", "."], "data", FolderUse::Read)]);
    assert_eq!(reads(&found), ["data"]);
    // The folder where the program runs is no content.
    let found = facts(&[call(&[".", "app"], ".", FolderUse::Read)]);
    assert_eq!(found, FolderFacts::default());
}

#[test]
fn a_path_that_is_no_content_gives_nothing() {
    for path in [
        "tests/a.md",
        // A folder with only templates.
        "app/mail",
        "app/migrations",
        "app/sql",
        "app/views/a.html",
        "queries/a.txt",
        "tmpl.gohtml",
        "app/.hidden",
        "not/here.md",
        "../outside.md",
        "/etc/hosts",
    ] {
        let found = facts(&[call(&["."], path, FolderUse::Read)]);
        assert_eq!(found, FolderFacts::default(), "{path}");
    }
}

#[test]
fn a_folder_with_templates_and_other_files_is_content() {
    let found = facts(&[call(&["app"], "mixed", FolderUse::Read)]);
    assert_eq!(reads(&found), ["app/mixed"]);
}

#[test]
fn a_held_folder_is_static_with_a_file_of_a_browser() {
    let found = facts(&[call(&["app"], "text", FolderUse::Hold)]);
    assert_eq!((reads(&found), served(&found)), (vec!["app/text"], vec![]));
    for (path, folder) in [("style", "app/style"), ("site", "app/site")] {
        let found = facts(&[call(&["app"], path, FolderUse::Hold)]);
        assert_eq!(
            (reads(&found), served(&found)),
            (vec![], vec![(folder, None)])
        );
    }
    // What a build writes: the core looks for its website; a file is none.
    let found = facts(&[call(&["app"], "dist", FolderUse::Hold)]);
    assert_eq!(served(&found), [("app/dist", None)]);
    let found = facts(&[call(&["app"], "data.bin", FolderUse::Hold)]);
    assert_eq!(found, FolderFacts::default());
}

#[test]
fn a_served_path_gives_its_folder() {
    let at = || FolderUse::Serve(Some("/s".to_owned()));
    let found = facts(&[call(&["."], "app/site/index.html", at())]);
    assert_eq!(served(&found), [("app/site", Some("/s"))]);
    // Out of the tree: the start that knows most folders of the path.
    let found = facts(&[call(&[".", "app"], "site/dist", at())]);
    assert_eq!(served(&found), [("app/site/dist", Some("/s"))]);
    let found = facts(&[call(&[".", "app"], "dist", at())]);
    assert_eq!(served(&found), [("dist", Some("/s"))]);
    for (path, text) in [("/var/www", SERVED_NOT_HERE), (".", SERVED_WITH_CODE)] {
        let found = facts(&[call(&["."], path, at())]);
        assert_eq!((served(&found), entries(&found)), (vec![], vec![text]));
    }
    let found = facts(&[call(&["."], "tests", at())]);
    assert_eq!(found, FolderFacts::default());
}

#[test]
fn two_calls_of_one_path_give_one_fact_at_the_lowest_line() {
    let mut first = call(&["."], "notes", FolderUse::Read);
    first.line = 3;
    let found = facts(&[call(&["."], "notes", FolderUse::Read), first]);
    assert_eq!(found.reads.len(), 1);
    assert_eq!(found.reads[0].place.line, Some(3));
}

#[test]
fn the_fixed_start_is_its_last_whole_folder() {
    for (start, folder) in [
        ("content/post-", "content"),
        ("content/", "content"),
        ("post-", "."),
        ("/post-", "/"),
    ] {
        assert_eq!(whole_folder(start), folder);
    }
}
