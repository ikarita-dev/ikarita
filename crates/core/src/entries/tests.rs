//! The tests of the entries (29a): the hash of the code, the order of the
//! sources, the quiet line, the pages and the change.

use std::collections::{BTreeMap, HashMap};
use std::io;

use ikarita_model::{Fact, FactName, Map, Place, Span};

use super::{Entry, code_hashes, entry_files, entry_text, put_entries};
use crate::build::CoreMap;
use crate::change;
use crate::code_text::NoComments;
use crate::pages::map_files;
use crate::source::FileBytes;
use crate::tests::maps::{MapMaker, described};

struct Files(HashMap<&'static str, Vec<u8>>);

impl FileBytes for Files {
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        self.0
            .get(path)
            .cloned()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }
}

fn files(list: &[(&'static str, &[u8])]) -> Files {
    Files(list.iter().map(|(p, b)| (*p, b.to_vec())).collect())
}

/// `crate:a` with `x` (its own file) and a module `in` written inside the
/// file of `x`, and a data store.
fn small() -> Map {
    MapMaker::new()
        .tops(&["crate:a", "d1:shop"])
        .inside("crate:a", &["module:a::x"])
        .inside("module:a::x", &["module:a::x::in"])
        .with("module:a::x", |part| {
            part.files = vec!["x.rs".to_owned()];
            part.code = Place::file("x.rs");
        })
        .with("module:a::x::in", |part| {
            part.code = Place::line("x.rs", 3);
            part.span = Some(Span {
                path: "x.rs".to_owned(),
                first_line: 3,
                last_line: 4,
            });
            part.description = None;
        })
        .with("d1:shop", |part| {
            part.facts = vec![Fact {
                name: FactName::Binding,
                value: "DB".to_owned(),
            }];
        })
        .build()
}

fn hash(map: &Map, part: &str, files: &Files) -> String {
    let part = map
        .parts
        .iter()
        .find(|item| item.name.as_str() == part)
        .expect("a part");
    code_hashes(map, &[part], files, &NoComments)
        .expect("a hash")
        .remove(0)
}

const X: &[u8] = b"//! X.\nfn x() {}\nmod in {\n}\n";

#[test]
fn the_hash_follows_each_kind_of_line() {
    let map = small();
    let disk = files(&[("x.rs", X)]);
    let first = hash(&map, "module:a::x", &disk);
    assert!(first.starts_with("sha256:") && first.len() == 23, "{first}");
    // The bytes of a file; each form of the line ends gives one hash.
    for same in [
        &b"//! X.\r\nfn x() {}\r\nmod in {\r\n}\r\n"[..],
        b"//! X.\rfn x() {}\rmod in {\r}\r",
    ] {
        let other = files(&[("x.rs", same)]);
        assert_eq!(hash(&map, "module:a::x", &other), first);
        assert_eq!(
            hash(&map, "module:a::x::in", &other),
            hash(&map, "module:a::x::in", &disk)
        );
    }
    let other = files(&[("x.rs", b"//! X.\nfn y() {}\nmod in {\n}\n")]);
    assert_ne!(hash(&map, "module:a::x", &other), first);
    // The place of a file does not count: a rename is the same code.
    let renamed = MapMaker { map: map.clone() }
        .with("module:a::x", |part| part.files = vec!["y.rs".to_owned()])
        .build();
    assert_eq!(hash(&renamed, "module:a::x", &files(&[("y.rs", X)])), first);
    // The span: only its lines count, also when they move down.
    let span = hash(&map, "module:a::x::in", &disk);
    assert_eq!(hash(&map, "module:a::x::in", &other), span);
    let mut moved = map.clone();
    let part = moved.parts.iter_mut().find(|part| part.span.is_some());
    let lines = part.and_then(|part| part.span.as_mut()).expect("a span");
    (lines.first_line, lines.last_line) = (4, 5);
    let down = files(&[("x.rs", b"\n//! X.\nfn x() {}\nmod in {\n}\n")]);
    assert_eq!(hash(&moved, "module:a::x::in", &down), span);
    // The parts directly inside, not a file of a part inside.
    let app = hash(&map, "crate:a", &disk);
    assert_eq!(hash(&map, "crate:a", &other), app);
    let without = MapMaker { map: map.clone() }
        .without("module:a::x::in")
        .without("module:a::x")
        .build();
    assert_ne!(hash(&without, "crate:a", &disk), app);
    // The facts.
    let store = hash(&map, "d1:shop", &disk);
    let changed = MapMaker { map }
        .with("d1:shop", |part| part.facts[0].value = "OTHER".to_owned())
        .build();
    assert_ne!(hash(&changed, "d1:shop", &disk), store);
}

#[test]
fn a_large_file_of_git_lfs_and_a_binary_file_have_one_hash() {
    let map = small();
    let content = b"picture \r\n with bytes\0";
    let oid = crate::hash::sha256_hex(content);
    let pointer =
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 23\n");
    assert_eq!(
        hash(&map, "module:a::x", &files(&[("x.rs", content)])),
        hash(&map, "module:a::x", &files(&[("x.rs", pointer.as_bytes())]))
    );
}

fn entry(text: &str, code: &str) -> Entry {
    Entry {
        text: text.to_owned(),
        by: Some("tool/model-1".to_owned()),
        at: Some("2026-03-01T09:00:00+09:00".to_owned()),
        commit: Some("1fd0b72c".repeat(5)),
        code: Some(code.to_owned()),
    }
}

fn core(map: Map) -> CoreMap {
    CoreMap {
        map,
        contents: Vec::new(),
        tree: Default::default(),
        reach: Default::default(),
        from_files: Vec::new(),
        unread: Vec::new(),
        flows: Vec::new(),
        tables: Default::default(),
        tables_made: Vec::new(),
        work: Default::default(),
    }
}

/// The map of `small` with entries by part.
fn with(entries: &[(&str, Entry)]) -> CoreMap {
    let mut made = core(small());
    let list: BTreeMap<&str, &Entry> = entries.iter().map(|(name, e)| (*name, e)).collect();
    put_entries(&mut made, &list, &files(&[("x.rs", X)]), &NoComments).expect("the entries");
    made
}

fn page(made: &CoreMap, path: &str) -> String {
    let files = map_files(&made.map, &made.reach, "1.2.3");
    let file = files.iter().find(|file| file.path == path).expect(path);
    String::from_utf8(file.bytes.clone()).expect("text")
}

#[test]
fn the_entry_comes_first_and_each_text_has_its_source() {
    let now = hash(&small(), "module:a::x", &files(&[("x.rs", X)]));
    let made = with(&[
        ("module:a::x", entry("From the file. More.", &now)),
        ("module:a::x::in", entry("Only the file.", "sha256:old")),
        ("d1:shop", entry("Keeps the orders.", "sha256:old")),
        ("module:gone", entry("Gone.", &now)),
    ]);
    let x = page(&made, "crate/a/x.md");
    assert!(x.contains("description: \"From the file.\""), "{x}");
    assert!(
        x.contains(
            "## What it does\n\nThe description file:\n\n> From the file. More.\n\nWritten by tool/model-1 on 2026-03-01, for commit 1fd0b72.\n\nThe doc comment:\n\n> The part x.\n"
        ),
        "{x}"
    );
    // One text only: no label. The code is another one: the quiet line.
    let inline = page(&made, "crate/a/x/in.md");
    assert!(
        inline.contains(
            "## What it does\n\n> Only the file.\n\nWritten by tool/model-1 on 2026-03-01, for commit 1fd0b72. The code changed after this text.\n\n## "
        ),
        "{inline}"
    );
    // A data store: its text, then its facts.
    let store = page(&made, "data-store/d1-shop.md");
    assert!(
        store.contains("description: \"Keeps the orders.\""),
        "{store}"
    );
    assert!(
        store.contains("after this text.\n\n- Binding: `DB`"),
        "{store}"
    );
    // With no entry again, the map is the map of the code.
    let mut again = made.clone();
    put_entries(&mut again, &BTreeMap::new(), &files(&[]), &NoComments).expect("no entry");
    assert_eq!(again.map, small());
}

#[test]
fn only_the_entry_changed_is_no_change_of_a_part() {
    let before = with(&[("module:a::x", entry("One text.", "sha256:old"))]);
    let now = with(&[("module:a::x", entry("Another text.", "sha256:old"))]);
    assert!(change(&now, &before).parts.is_empty());
}

#[test]
fn the_hash_of_the_entry_says_that_the_description_is_not_updated() {
    let at = |code: &str, doc: &str| {
        let mut made = with(&[("module:a::x", entry("One text.", code))]);
        for part in &mut made.map.parts {
            if part.name.as_str() == "module:a::x"
                && let (Some(old), Some(new)) = (&mut part.description, described(doc))
            {
                old.doc_comment = new.doc_comment;
            }
        }
        made
    };
    let now = hash(&small(), "module:a::x", &files(&[("x.rs", X)]));
    let stale = change(&at("sha256:old", "New."), &at("sha256:old", "Old."));
    assert!(stale.parts.iter().any(|part| part.description_not_updated));
    let fresh = change(&at(&now, "New."), &at("sha256:old", "Old."));
    assert!(!fresh.parts.iter().any(|part| part.description_not_updated));
}

#[test]
fn the_file_of_a_part_is_the_file_of_its_app() {
    let found = entry_files(&small());
    let of = |name: &str| {
        found
            .iter()
            .find(|(part, _)| part.as_str() == name)
            .map(|(_, (app, file))| (app.as_ref().map(|app| app.as_str()), file.as_str()))
    };
    let app = Some((Some("crate:a"), "descriptions/crate/a.toml"));
    assert_eq!(of("crate:a"), app);
    assert_eq!(of("module:a::x::in"), app);
    assert_eq!(of("d1:shop"), Some((None, "descriptions/top.toml")));
}

#[test]
fn the_rules_of_a_text() {
    assert_eq!(
        entry_text("\r\n One line.  \r\nTwo.\n\n").as_deref(),
        Ok(" One line.\nTwo.")
    );
    for (text, rule) in [
        ("  \n", "Write at least one sentence."),
        ("```\ncode\n```", "Write at least one sentence."),
        ("A bell \u{7}.", "Remove the control characters."),
        ("Escape \u{1b}[31m.", "Remove the control characters."),
        (&"a".repeat(2_001)[..], "Use at most 2 000 bytes."),
    ] {
        assert_eq!(entry_text(text), Err(rule));
    }
    assert!(entry_text(&"é".repeat(1_000)).is_ok());
}
