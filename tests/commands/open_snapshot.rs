//! The snapshot inside the page of `open --out` (14a): its encoding, the
//! keys of its top level, a line that points to its direct relation, and
//! what it must never hold.

use std::fs;

use serde_json::Value;

use super::harness::TestRepo;

/// The snapshot inside a page (12a, "The data inside the page").
fn snapshot_of(page: &str) -> Value {
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    serde_json::from_str(&page[start..end]).expect("the snapshot parses")
}

/// The keys of the top object of a JSON text with no spaces, in order.
fn top_keys(text: &str) -> Vec<String> {
    let (mut depth, mut keys, mut string, mut escaped) = (0, Vec::new(), None, false);
    for (at, c) in text.char_indices() {
        match (string, c) {
            (Some(_), '\\') if !escaped => escaped = true,
            (Some(start), '"') if !escaped => {
                if depth == 1 && text[at + 1..].starts_with(':') {
                    keys.push(text[start..at].to_owned());
                }
                string = None;
            }
            (Some(_), _) => escaped = false,
            (None, '"') => string = Some(at + 1),
            (None, '{' | '[') => depth += 1,
            (None, '}' | ']') if depth == 1 => break,
            (None, '}' | ']') => depth -= 1,
            _ => {}
        }
    }
    keys
}

#[test]
fn the_snapshot_follows_14a() {
    let repo = TestRepo::with_example("example-shop");
    repo.write("crates/shop-core/src/lib.rs.new", "x\n");
    let money = repo.read("crates/shop-core/src/money.rs");
    repo.write(
        "crates/shop-core/src/money.rs",
        &format!("{money}// changed\n"),
    );
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "open=crate:shop-api"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let snapshot = snapshot_of(&page);
    let data = page.split("id=\"ikarita-data\">").nth(1).expect("the data");
    // 14a, "The encoding": no space and no line end between the tokens.
    let block = &data[..data.find("</script>").expect("its end")];
    assert!(!block.contains('\n') && !block.contains("\": "));
    assert_eq!(
        top_keys(data),
        [
            "snapshot",
            "made",
            "mode",
            "repository",
            "commit",
            "uncommitted",
            "start",
            "homeOpen",
            "folders",
            "tree",
            "now",
            "reach",
            "ways",
            "wayLimits",
            "notFollowed",
            "canReach",
            "compared",
            "change",
            "levels",
            "ages",
            "codeLinks",
            "descriptionFiles",
            "served"
        ]
    );
    assert_eq!(snapshot["snapshot"], 16);
    // 29c: only the page of the local server names the description files.
    assert_eq!(snapshot["descriptionFiles"], Value::Null);
    assert_eq!(snapshot["served"], false);
    assert_eq!(snapshot["start"], "open=crate:shop-api");
    assert_eq!(snapshot["uncommitted"], true);
    // 12e, step 5: only the changed file that the map names; the new file
    // that it does not name is nowhere in the page (14a, "What a snapshot
    // must never hold", 7).
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"],
        serde_json::json!(["crates/shop-core/src/money.rs"])
    );
    assert!(!page.contains("lib.rs.new"));
    // Level 1, the parts with parts inside (with `crate:shop-admin` and its
    // binary, D366), and the folder `crates/` (20a).
    assert_eq!(snapshot["levels"].as_array().map(Vec::len), Some(8));
    assert_eq!(snapshot["levels"][0]["open"], Value::Null);
    assert_eq!(snapshot["levels"][0]["data"]["facts"]["parts"], 4);
    assert_eq!(
        snapshot["folders"],
        serde_json::json!([{
            "name": "dir:crates",
            "path": "crates",
            "label": "crates/",
            "holder": null,
            "items": ["crate:shop-admin", "crate:shop-api", "crate:shop-cli",
                "crate:shop-core", "crate:shop-notify", "crate:shop-store"],
            "relations": snapshot["folders"][0]["relations"].clone(),
        }])
    );
    assert!(snapshot["folders"][0]["relations"].as_u64() > Some(0));
    check_lines(&snapshot);
    // Only the entries with a place, which the card shows (D543).
    let entries = snapshot["now"]["notLookedFor"].as_array().expect("a list");
    assert!(entries.iter().all(|entry| !entry["place"].is_null()));
    // 14a, "What a snapshot must never hold", 2 and 3: no absolute path,
    // no home folder.
    for text in [
        repo.folder().to_string_lossy().into_owned(),
        "/Users/".to_owned(),
        "/home/".to_owned(),
    ] {
        assert!(!data.contains(&text), "the snapshot holds {text}");
    }
}

/// 14a, "The lines of a level in the snapshot": the lines of the data and
/// of the places have one length; the line at the same position has its
/// direct relation (from, to) by its index in `now`, and no list of the
/// relations behind it (D162).
pub(super) fn check_lines(snapshot: &Value) {
    let list = |value: &Value| value.as_array().expect("a list").clone();
    let relations = list(&snapshot["now"]["relations"]);
    let relation = |index: &Value| {
        let at = usize::try_from(index.as_u64().expect("an index")).expect("small");
        let found = &relations[at];
        (found["from"].clone(), found["to"].clone())
    };
    let mut direct_lines = 0;
    for level in list(&snapshot["levels"]) {
        let (data, places) = (
            list(&level["data"]["lines"]),
            list(&level["places"]["lines"]),
        );
        assert_eq!(data.len(), places.len());
        for (line, place) in data.iter().zip(&places) {
            let mut keys: Vec<_> = line.as_object().expect("a line").keys().collect();
            keys.sort();
            assert_eq!(keys, ["direct", "exact", "insideCount"]);
            if place["removed"] == true {
                // The relations of a removed line are of the compared map.
                assert!(line["direct"].is_null());
                continue;
            }
            let ends = (place["from"].clone(), place["to"].clone());
            if !line["direct"].is_null() {
                assert_eq!(relation(&line["direct"]), ends);
                direct_lines += 1;
            }
        }
    }
    assert!(direct_lines > 0);
}

/// A list of keys in byte order, as a `Value` gives the keys of an object.
fn sorted(list: &[&str]) -> Vec<String> {
    let mut list: Vec<String> = list.iter().map(|key| (*key).to_owned()).collect();
    list.sort();
    list
}

/// D162: the snapshot holds no key that the page never reads (14a, "The
/// map data in the snapshot"), in `now`, in the removed parts and in the
/// places of a level.
#[test]
fn the_snapshot_holds_no_key_that_the_page_never_reads() {
    let repo = super::open_change::before_and_after("example-fleet", true);
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", "HEAD~1"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let snapshot = snapshot_of(&page);
    let keys = |value: &Value| -> Vec<String> {
        value
            .as_object()
            .expect("an object")
            .keys()
            .cloned()
            .collect()
    };
    let removed = snapshot["change"]["removedParts"]
        .as_array()
        .expect("the removed parts");
    assert!(!removed.is_empty());
    let parts = snapshot["now"]["parts"].as_array().expect("the parts");
    for part in parts.iter().chain(removed) {
        let expected = [
            "name",
            "role",
            "form",
            "word",
            "label",
            "parent",
            "outputs",
            "description",
            "facts",
            "tags",
            "entryPoints",
            "pages",
            "code",
        ];
        assert_eq!(keys(part), sorted(&expected));
        for (text, expected) in [
            ("docComment", &["text"][..]),
            ("manifestDescription", &["text", "file"][..]),
        ] {
            let text = &part["description"][text];
            if text.is_object() {
                assert_eq!(keys(text), sorted(expected));
            }
        }
        for entry in part["entryPoints"].as_array().expect("a list") {
            assert_eq!(keys(entry), sorted(&["interface", "label", "place"]));
        }
        for item in part["pages"].as_array().expect("a list") {
            assert_eq!(keys(item), sorted(&["label", "place"]));
        }
    }
    // The items of the change of example-fleet: none; the test of
    // example-shop compares them (`open_change`).
    for level in snapshot["levels"].as_array().expect("the levels") {
        let places = &level["places"];
        let mut expected = vec![
            "width", "height", "frame", "head", "path", "contains", "boxes", "lines",
        ];
        // The places of now, in their short form, only where they differ
        // (D271).
        if places.get("now").is_some() {
            expected.push("now");
            assert_eq!(
                keys(&places["now"]),
                sorted(&["height", "frame", "head", "contains", "y", "lines"])
            );
        }
        // The boxes of the top folders with no part (33a, D759).
        if let Some(quiet) = places.get("quiet") {
            expected.push("quiet");
            assert_eq!(keys(quiet), ["boxes", "width"]);
        }
        assert_eq!(keys(places), sorted(&expected));
        for item in places["boxes"].as_array().expect("the boxes") {
            assert!(item.get("row").is_none());
        }
    }
    assert!(!page.contains("\"files\":") && !page.contains("\"span\":"));
    assert!(!page.contains("\"lastLine\":") && !page.contains("\"pattern\":"));
    assert!(!page.contains("\"behind\":") && !page.contains("\"rowCount\":"));
}
