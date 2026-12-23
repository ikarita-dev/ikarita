//! The change of a content folder (28a, "The files"; D507): a changed lesson, a changed reader (D546), and a new page that shows the folder.

use ikarita_model::{Fact, FactKind, FactName, Found, Place, ReadFact, ReaderId, Relation};

use super::tests::{APP_FILES, child, js, made, read, website};
use crate::build::CoreMap;
use crate::change::{Change, PartChangeKind, change};
use crate::tests::kinds::{CRATE, D1, MODULE, map_part};
use crate::tests::{folder, name, part};

#[test]
fn a_changed_lesson_changes_only_the_content_folder() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for content in &mut now.contents {
        if content.part.as_str() == "content-folder:content" {
            content.files[0].sha256 = "other".to_owned();
            content.files.remove(2);
        }
    }
    let data = change(&now, &before);
    assert_eq!(data.parts.len(), 1);
    let item = &data.parts[0];
    assert_eq!(item.part.as_str(), "content-folder:content");
    assert_eq!(item.change, Some(PartChangeKind::Changed));
    assert_eq!(item.files, ["content/lessons/one.mdx", "content/readme.MD"]);
    // The part that reads it, and on level 1 its App.
    assert_eq!(
        affected(&data),
        [("", "crate:app"), ("crate:app", "module:a")]
    );
}

/// The open part and the part of each mark "may be affected".
fn affected(data: &Change) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    for level in &data.levels {
        let open = level.open.as_ref().map_or("", |open| open.as_str());
        for item in &level.boxes {
            if item.mark.as_str() == "may-be-affected" {
                found.push((open, item.part.as_str()));
            }
        }
    }
    found
}

/// The change data after a change of the file of one part.
fn edited(before: &CoreMap, part: &str) -> Change {
    let mut now = before.clone();
    for content in &mut now.contents {
        if content.part.as_str() == part {
            content.files[0].sha256 = "other".to_owned();
        }
    }
    change(&now, before)
}

/// The website, whose file reads both folders and a database, and an App
/// `edge` whose file reads both folders too.
fn two_readers() -> CoreMap {
    let reads = |from: &str, path: &str| {
        ["content", "app/public"].map(|to| ReadFact {
            from: name(from),
            path: to.to_owned(),
            open: false,
            place: Place::line(path, 3),
        })
    };
    let mut edge = part("crate:edge", &CRATE, "edge/package.json");
    edge.folder = Some(folder("edge"));
    let mut facts = website(reads("module:a", "app/lib/a.ts").to_vec());
    facts.parts.push(edge);
    facts
        .parts
        .push(child("module:b", &MODULE, "crate:edge", "edge/b.ts"));
    facts.reads.extend(reads("module:b", "edge/b.ts"));
    let mut files = APP_FILES.to_vec();
    files.extend(["edge/b.ts", "edge/package.json"]);
    let mut made = made(&files, vec![(ReaderId::Js, facts)]);
    let database = map_part("d1:db", &D1, "db", None, Place::line("app/w.toml", 1));
    made.map.parts.push(database);
    made.map.relations.push(Relation {
        from: name("module:a"),
        to: name("d1:db"),
        exact: true,
        found: vec![Found {
            fact: FactKind::Binding,
            place: Place::line("app/lib/a.ts", 4),
            name: Some("DB".to_owned()),
        }],
    });
    made.map.sort();
    made
}

#[test]
fn a_changed_reader_marks_no_folder_but_marks_a_database() {
    let before = two_readers();
    // Only the database, on level 1 and inside the App. The App `edge` uses
    // the App `app`, which changed inside: the general rule (D51).
    assert_eq!(
        affected(&edited(&before, "module:a")),
        [
            ("", "crate:edge"),
            ("", "d1:db"),
            ("crate:app", "d1:db"),
            ("crate:edge", "module:b"),
        ]
    );
    // A reader in another App marks nothing, on each level.
    assert_eq!(affected(&edited(&before, "module:b")), []);
}

#[test]
fn a_changed_static_file_marks_its_readers() {
    let data = edited(&two_readers(), "static-folder:app/public");
    let found = affected(&data);
    assert!(found.contains(&("", "crate:edge")), "{found:?}");
    assert!(found.contains(&("crate:app", "module:a")), "{found:?}");
    assert!(found.contains(&("crate:edge", "module:b")), "{found:?}");
}

#[test]
fn a_new_page_that_shows_the_folder_changes_its_card_with_no_changed_file() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for part in &mut now.map.parts {
        if part.name.as_str() == "content-folder:content" {
            part.facts.push(Fact {
                name: FactName::ShownAt,
                value: "/learn".to_owned(),
            });
        }
    }
    // The card shows a different text (D139).
    let data = change(&now, &before);
    assert_eq!(data.parts[0].change, Some(PartChangeKind::Changed));
    assert_eq!(data.parts[0].files, [""; 0]);
}
