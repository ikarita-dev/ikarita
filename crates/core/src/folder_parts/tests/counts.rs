//! The facts `files` and `folders` of a folder part.

use ikarita_model::ReaderId;

use super::{facts, find, made, read, website};

#[test]
fn the_groups_of_the_files() {
    let value = |files: &[&str]| super::super::files_value(files);
    assert_eq!(
        value(&["a/b.svg", "LICENSE", "c.d.svg"]),
        "2 .svg, 1 LICENSE"
    );
    assert_eq!(
        value(&["a.e", "a.d", "a.c", "a.b", "b.b"]),
        "2 .b, 1 .c, 1 .d, 1 other"
    );
    assert_eq!(value(&["x."]), "1 x.");
    assert_eq!(value(&[]), "0");
}

#[test]
fn templates_that_no_read_reaches_do_not_count() {
    let files = [
        "app/lib/a.ts",
        "app/package.json",
        "app/public/help.html",
        "app/public/js/menu.js",
        "app/public/logo.svg",
        "text/base.hbs",
        "text/mail/one.hbs",
        "text/words/a.json",
    ];
    for (path, count, folders) in [
        ("text/words/a.json", "1 .json", "words"),
        ("text/mail", "1 .hbs, 1 .json", "mail, words"),
        ("text", "2 .hbs, 1 .json", "mail, words"),
    ] {
        let made = made(
            &files,
            vec![(ReaderId::Js, website(vec![read(path, false)]))],
        );
        let part = find(&made, "content-folder:text");
        assert_eq!(
            facts(part),
            [("files", count), ("folders", folders)],
            "{path}"
        );
        // The part still owns each file: a change of one is on the map.
        assert_eq!(part.files.len(), 3, "{path}");
    }
}

#[test]
fn at_most_five_folders() {
    let mut files: Vec<String> = ["f", "e", "d", "c", "b", "a"]
        .iter()
        .map(|name| format!("content/{name}/x.md"))
        .collect();
    files.push("app/lib/a.ts".to_owned());
    files.push("app/package.json".to_owned());
    files.push("app/public/logo.svg".to_owned());
    files.push("app/public/js/menu.js".to_owned());
    files.push("app/public/help.html".to_owned());
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let made = made(
        &files,
        vec![(ReaderId::Js, website(vec![read("content", false)]))],
    );
    let content = find(&made, "content-folder:content");
    assert_eq!(facts(content)[1], ("folders", "a, b, c, d, e, …"));
}
