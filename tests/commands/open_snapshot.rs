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
            "tool",
            "made",
            "mode",
            "repository",
            "commit",
            "uncommitted",
            "start",
            "homeOpen",
            "now",
            "compared",
            "change",
            "levels",
            "ages",
            "codeLinks"
        ]
    );
    assert_eq!(snapshot["snapshot"], 1);
    assert_eq!(snapshot["start"], "open=crate:shop-api");
    assert_eq!(snapshot["uncommitted"], true);
    assert_eq!(
        snapshot["codeLinks"]["notCommitted"][0],
        "crates/shop-core/src/lib.rs.new"
    );
    assert_eq!(snapshot["levels"].as_array().map(Vec::len), Some(6));
    assert_eq!(snapshot["levels"][0]["open"], Value::Null);
    assert_eq!(snapshot["levels"][0]["data"]["facts"]["parts"], 9);
    check_lines(&snapshot);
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
/// direct relation (from, to) and the relations behind it by their index
/// in `now`.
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
            assert!(line.get("from").is_none() && line.get("removed").is_none());
            if place["removed"] == true {
                // The relations of a removed line are of the compared map.
                assert!(line["direct"].is_null() && list(&line["behind"]).is_empty());
                continue;
            }
            let ends = (place["from"].clone(), place["to"].clone());
            let behind: Vec<_> = list(&line["behind"]).iter().map(relation).collect();
            if !line["direct"].is_null() {
                assert_eq!(relation(&line["direct"]), ends);
                assert!(behind.contains(&ends));
                direct_lines += 1;
            }
            let inside = behind.len() - usize::from(!line["direct"].is_null());
            assert_eq!(line["insideCount"], inside);
        }
    }
    assert!(direct_lines > 0);
}
