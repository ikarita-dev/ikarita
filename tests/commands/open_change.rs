//! The change on the page of `open` (12c, 07c, 13a, 14a): with an example
//! and its `-before` example as the compared point, the snapshot holds the
//! change data of `expected/change.json`, the compared point of `--since`,
//! and, on each level, the counts of the summary are the marks of the
//! boxes that the change view shows.

use std::collections::BTreeSet;
use std::fs;

use serde_json::Value;

use super::harness::{TestRepo, example};
use super::open_snapshot::check_lines;

/// The snapshot inside a page (12a, "The data inside the page").
fn snapshot_of(page: &str) -> Value {
    let start =
        page.find("id=\"ikarita-data\">").expect("the data block") + "id=\"ikarita-data\">".len();
    let end = start + page[start..].find("</script>").expect("its end");
    serde_json::from_str(&page[start..end]).expect("the snapshot parses")
}

/// A repository with the `-before` example committed, then the example
/// itself: committed when `commit` is true, else left as changes that are
/// not committed.
pub(super) fn before_and_after(name: &str, commit: bool) -> TestRepo {
    let repo = TestRepo::with_example(&format!("{name}-before"));
    repo.git(&["rm", "-r", "-q", "--", "."]);
    repo.copy(&example(name).join("repo"));
    if commit {
        repo.commit_all();
    }
    repo
}

fn page_of(repo: &TestRepo, since: &str) -> Value {
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", since]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    snapshot_of(&fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page"))
}

/// `expected/change.json` in the form of the snapshot (14a, "The map data
/// in the snapshot"; D162): without the keys that the page never reads.
fn expected_change(name: &str) -> Value {
    let path = example(name).join("expected/change.json");
    let mut change: Value =
        serde_json::from_str(&fs::read_to_string(path).expect("change.json")).expect("JSON");
    let remove = |value: &mut Value, keys: &[&str]| {
        let object = value.as_object_mut().expect("an object");
        for key in keys {
            assert!(object.remove(*key).is_some(), "no {key}");
        }
    };
    let each = |value: &mut Value| value.as_array_mut().expect("a list").clone();
    let mut parts = each(&mut change["removedParts"]);
    for part in &mut parts {
        remove(part, &["kind", "span", "files"]);
        for text in ["docComment", "manifestDescription"] {
            if part["description"][text].is_object() {
                let file = part["description"][text]["place"]["path"]
                    .as_str()
                    .and_then(|path| path.rsplit('/').next())
                    .map(str::to_owned);
                remove(&mut part["description"][text], &["place", "lastLine"]);
                if let (Some(file), "manifestDescription") = (file, text) {
                    part["description"][text]["file"] = Value::from(file);
                }
            }
        }
        // The page has the key only for a part with an entry (D548).
        if part["description"].is_object() && part["description"]["descriptionFile"].is_null() {
            remove(&mut part["description"], &["descriptionFile"]);
        }
        for key in ["entryPoints", "pages"] {
            for item in part[key].as_array_mut().expect("a list") {
                remove(item, &["pattern"]);
            }
        }
    }
    change["removedParts"] = Value::Array(parts);
    for part in change["parts"].as_array_mut().expect("the parts") {
        for key in ["entryPoints", "pages"] {
            for item in part[key].as_array_mut().expect("a list") {
                remove(&mut item["item"], &["pattern"]);
            }
        }
    }
    change
}

fn texts(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

/// The parts of a list of boxes.
fn texts_of(boxes: &Value) -> BTreeSet<String> {
    let boxes = boxes.as_array().expect("boxes").iter();
    let part = |item: &Value| item["part"].as_str().expect("a part").to_owned();
    boxes.map(part).collect()
}

/// The marks of each level agree with its places and its counts (07c,
/// "The counts of a level"; 12c, "The change view").
fn check_levels(snapshot: &Value) {
    let change = &snapshot["change"];
    let removed: BTreeSet<&str> = change["removedParts"]
        .as_array()
        .expect("removedParts")
        .iter()
        .filter_map(|part| part["name"].as_str())
        .collect();
    let levels = super::long_form::levels(snapshot);
    let marks = change["levels"]
        .as_array()
        .expect("the change of the levels");
    assert_eq!(levels.len(), marks.len());
    for (level, marked) in levels.iter().zip(marks) {
        let open = &level["open"];
        assert_eq!(&marked["open"], open);
        // The view Change has its own picture only when it is another one.
        let places = level.get("change").unwrap_or(level);
        let mut now = texts_of(&level["boxes"]);
        // The parts that `+N more` hides in the view Structure (33j).
        if let Some(full) = level.get("full") {
            now.extend(texts_of(&full["boxes"]));
        }
        let boxes: Vec<&Value> = places["boxes"].as_array().expect("boxes").iter().collect();
        let mark_of = |part: &str| {
            marked["boxes"]
                .as_array()
                .expect("marks")
                .iter()
                .find(|mark| mark["part"] == part)
                .and_then(|mark| mark["mark"].as_str())
        };
        let mut counts = [0_u64; 4];
        for place in &boxes {
            let part = place["part"].as_str().expect("a part");
            if !now.contains(part) {
                assert!(removed.contains(part), "{open}: {part} is change only");
                assert_eq!(mark_of(part), Some("removed"), "{open}: {part}");
            }
            // A folder of the first picture: its Apps have the marks (33j).
            if open.is_null() && place["look"] == "frame" {
                continue;
            }
            let at = match mark_of(part) {
                Some("new") => 0,
                Some("changed") => 1,
                Some("removed") => 2,
                Some("may-be-affected") => 3,
                Some(other) => panic!("{open}: an unknown mark {other}"),
                None => continue,
            };
            counts[at] += 1;
        }
        let names: BTreeSet<&str> = boxes.iter().filter_map(|b| b["part"].as_str()).collect();
        for mark in marked["boxes"].as_array().expect("marks") {
            let part = mark["part"].as_str().expect("a part");
            assert!(names.contains(part), "{open}: {part} has a mark and no box");
        }
        let want = &marked["counts"];
        assert_eq!(
            counts.to_vec(),
            ["new", "changed", "removed", "mayBeAffected"]
                .iter()
                .map(|key| want[key].as_u64().expect("a count"))
                .collect::<Vec<_>>(),
            "{open}: the counts are the marks of the boxes"
        );
        let removed_places: BTreeSet<(String, String)> = places["lines"]
            .as_array()
            .expect("lines")
            .iter()
            .filter(|line| line["removed"] == true)
            .map(|line| (line["from"].to_string(), line["to"].to_string()))
            .collect();
        let removed_lines: BTreeSet<(String, String)> = marked["lines"]
            .as_array()
            .expect("line changes")
            .iter()
            .filter(|line| line["change"] == "removed")
            .map(|line| (line["from"].to_string(), line["to"].to_string()))
            .collect();
        assert_eq!(removed_places, removed_lines, "{open}: the removed lines");
    }
}

#[test]
fn the_page_of_example_fleet_holds_the_change_since_example_fleet_before() {
    let repo = before_and_after("example-fleet", true);
    let snapshot = page_of(&repo, "HEAD~1");
    let before = repo.git(&["rev-parse", "HEAD~1"]);
    assert_eq!(snapshot["compared"]["case"], "since");
    assert_eq!(snapshot["compared"]["commit"], before.trim());
    let words = format!("HEAD~1 ({})", &before[..7]);
    assert_eq!(snapshot["compared"]["since"], words);
    assert_eq!(snapshot["compared"]["message"], Value::Null);
    assert_eq!(snapshot["uncommitted"], false);
    assert_eq!(snapshot["change"], expected_change("example-fleet"));
    check_levels(&snapshot);
    check_lines(&snapshot);
    // Level 1 has the Apps in their folder (33j).
    let level = &snapshot["change"]["levels"][0];
    let first = &level["counts"];
    assert_eq!(
        (&first["new"], &first["changed"], &first["removed"]),
        (&Value::from(1), &Value::from(4), &Value::from(1))
    );
    // The one line for many libraries is new only for the new program, and
    // the program that is gone has one removed line.
    let lines = level["lines"].as_array().expect("lines").iter();
    let joined = lines.filter(|line| line["to"] == "dir:crates");
    let joined: Vec<(&Value, &Value)> = joined
        .map(|line| (&line["from"], &line["change"]))
        .collect();
    let (gone, new) = ("crate:fleet-legacy-import", "crate:fleet-simulator");
    assert_eq!(
        joined,
        [
            (&Value::from(gone), &Value::from("removed")),
            (&Value::from(new), &Value::from("new"))
        ]
    );
}

#[test]
fn the_page_of_example_shop_holds_the_change_and_says_it_is_not_committed() {
    let repo = before_and_after("example-shop", false);
    let snapshot = page_of(&repo, "HEAD");
    assert_eq!(snapshot["compared"]["case"], "since");
    let words = format!("HEAD ({})", &repo.git(&["rev-parse", "HEAD"])[..7]);
    assert_eq!(snapshot["compared"]["since"], words);
    assert_eq!(snapshot["uncommitted"], true);
    assert!(!texts(&snapshot["codeLinks"]["notCommitted"]).is_empty());
    assert_eq!(snapshot["change"], expected_change("example-shop"));
    check_levels(&snapshot);
    check_lines(&snapshot);
    // 07c, "The counts of a level": level 1 of this pair, with the Apps in
    // the folder `crates/` (33j), and the picture of `crates/`.
    assert_eq!(
        snapshot["change"]["levels"][0]["counts"],
        serde_json::json!({ "new": 1, "changed": 4, "removed": 1, "mayBeAffected": 3 })
    );
    let crates = snapshot["change"]["levels"]
        .as_array()
        .and_then(|levels| levels.iter().find(|level| level["open"] == "dir:crates"))
        .expect("the picture of crates/");
    assert_eq!(
        crates["counts"],
        serde_json::json!({ "new": 1, "changed": 4, "removed": 1, "mayBeAffected": 3 })
    );
}
