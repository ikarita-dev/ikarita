//! The JSON documents of `map` and `check` (10a, 10d, 10e "JSON"): each
//! parses, is the only text on standard output, has its keys in the order
//! of 10d, ends with one LF, and has one item of `warnings` for each line
//! of a warning or a note on standard error.

use serde_json::Value;

use super::harness::{Ran, TestRepo};

/// The keys of the objects at the indent, in their order, between the
/// line that opens the object `key` and the line that closes it.
fn keys(text: &str, key: &str, indent: usize) -> Vec<String> {
    let open = format!("{}\"{key}\": {{", " ".repeat(indent - 2));
    let close = format!("{}}}", " ".repeat(indent - 2));
    let at = format!("{}\"", " ".repeat(indent));
    let mut inside = false;
    let mut found = Vec::new();
    for line in text.lines() {
        if !inside {
            inside = line == open;
            continue;
        }
        if line == close || line == format!("{close},") {
            break;
        }
        if let Some(rest) = line.strip_prefix(&at)
            && let Some((name, _)) = rest.split_once("\":")
        {
            found.push(name.to_owned());
        }
    }
    found
}

fn document(ran: &Ran) -> Value {
    assert!(ran.stdout.ends_with("}\n") && !ran.stdout.ends_with("\n\n"));
    let value: Value = serde_json::from_str(&ran.stdout).expect("one JSON document");
    assert_eq!(value.as_object().map(serde_json::Map::len), Some(1));
    value
}

fn warnings_match_standard_error(value: &Value, ran: &Ran) {
    let lines = ran.stderr.lines().count();
    let items = value["warnings"].as_array().map_or(0, Vec::len);
    assert_eq!(items, lines, "{}", ran.stderr);
}

#[test]
fn the_document_of_map() {
    let repo = TestRepo::with_example("example-shop");
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    assert_eq!(ran.code, Some(0));
    let value = document(&ran);
    assert_eq!(
        keys(&ran.stdout, "map", 4),
        [
            "dryRun",
            "first",
            "folder",
            "files",
            "counts",
            "setup",
            "hooks",
            "hooksMissing",
            "resolvedConflicts",
            "foreign",
            "warnings",
            "data"
        ]
    );
    assert_eq!(
        keys(&ran.stdout, "counts", 6),
        [
            "new",
            "changed",
            "deleted",
            "unchanged",
            "parts",
            "codeParts",
            "noDescription"
        ]
    );
    let result = &value["map"];
    assert_eq!(result["folder"], "docs/ikarita");
    // A first map with --dry-run lists the actions of the setup with
    // `done` false, and checks no hook (10d).
    let actions: Vec<(&str, bool)> = result["setup"]
        .as_array()
        .expect("setup")
        .iter()
        .map(|action| {
            (
                action["action"].as_str().unwrap_or_default(),
                action["done"].as_bool().unwrap_or(true),
            )
        })
        .collect();
    assert_eq!(
        actions,
        [
            ("hooks-installed", false),
            ("merge-driver-set", false),
            ("ci-job-written", false)
        ]
    );
    assert_eq!(result["setup"][2]["path"], ".github/workflows/ikarita.yml");
    assert_eq!(result["hooks"], "not-checked");
    assert_eq!(result["resolvedConflicts"], false);
    warnings_match_standard_error(result, &ran);
    let files = result["files"].as_array().expect("files");
    assert_eq!(files.len(), 34);
    let mut paths: Vec<&str> = files
        .iter()
        .filter_map(|file| file["path"].as_str())
        .collect();
    let sorted = {
        let mut sorted = paths.clone();
        sorted.sort_unstable();
        sorted
    };
    assert_eq!(paths, sorted);
    paths.dedup();
    assert_eq!(paths.len(), 34);
    assert_eq!(files[0]["path"], "docs/ikarita/.gitattributes");
    assert_eq!(files[0]["action"], "new");
    assert_eq!(keys(&ran.stdout, "data", 6)[0], "format");
}

#[test]
fn the_document_of_check() {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(1));
    let value = document(&ran);
    assert_eq!(
        keys(&ran.stdout, "check", 4),
        [
            "current",
            "noMap",
            "folder",
            "version",
            "files",
            "counts",
            "setup",
            "hooks",
            "hooksMissing",
            "descriptions",
            "warnings"
        ]
    );
    assert_eq!(keys(&ran.stdout, "version", 6), ["map", "tool"]);
    assert_eq!(
        keys(&ran.stdout, "counts", 6),
        ["same", "different", "missing", "extra", "foreign"]
    );
    let result = &value["check"];
    assert_eq!(result["files"][0]["path"], "docs/ikarita/notes.txt");
    assert_eq!(result["files"][0]["group"], "foreign");
    warnings_match_standard_error(result, &ran);
}

#[test]
fn the_error_object() {
    let repo = TestRepo::new();
    let ran = repo.run(&["check", "--bogus", "--json"]);
    assert_eq!(ran.code, Some(2));
    let value = document(&ran);
    assert_eq!(
        keys(&ran.stdout, "error", 4),
        ["code", "message", "details"]
    );
    assert_eq!(value["error"]["details"], Value::Array(Vec::new()));
    // The usage error is JSON also when --json comes first.
    let ran = repo.run(&["map", "--json", "--bogus"]);
    assert_eq!(document(&ran)["error"]["code"], "usage");
}

#[test]
fn a_place_with_no_line_is_its_path() {
    let repo = TestRepo::with_example("wrangler-all-kinds");
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let value = document(&ran);
    let parts = value["map"]["data"]["parts"].as_array().expect("parts");
    for part in parts {
        let path = part["code"]["path"].as_str().unwrap_or_default();
        assert!(!path.contains(':'), "{path}");
    }
}
