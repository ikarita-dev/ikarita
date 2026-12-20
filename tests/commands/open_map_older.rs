//! `open` with a committed map that an older tool made (10c, 11c; D497):
//! the note `map-older` of `check`, also in the JSON result, and the
//! `<meta>` that gives the page the version of the map. Nothing for the
//! same version, for no map, and for a build from source.

use std::ffi::OsString;
use std::fs;

use serde_json::Value;

use super::harness::{RELEASE_VARIABLE, Ran, TestRepo};

/// The `<meta>` of a page whose committed map is older (D497).
const META: &str = "<meta name=\"ikarita-map-older\" content=\"0.0.1\">";

/// example-shop with its map, committed; `older` sets the version of the
/// map to 0.0.1.
fn mapped(older: bool) -> TestRepo {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    if older {
        let readme = repo.read("docs/ikarita/README.md").replace(
            &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
            "x-ikarita-version: \"0.0.1\"",
        );
        repo.write("docs/ikarita/README.md", &readme);
    }
    repo.commit_all();
    repo
}

/// The note `map-older` of 11c, as `check` prints it.
fn note() -> String {
    format!(
        "the map was made by ikarita 0.0.1, and this is ikarita {}. Run \"ikarita map\" and commit to update the map.",
        env!("CARGO_PKG_VERSION")
    )
}

/// `open --out`, with more variables; gives the run and the page.
fn open_out(repo: &TestRepo, more: &[&str], env: &[(&str, &OsString)]) -> (Ran, String) {
    let mut args = vec!["open", "--out", "../tmp/map.html"];
    args.extend_from_slice(more);
    let ran = repo.run_with(&args, env);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    (ran, page)
}

/// `open` with no browser (`CI`): gives the run and the page of the mode
/// `local` in the cache folder.
fn open_local(repo: &TestRepo) -> (Ran, String) {
    let ci = OsString::from("true");
    let ran = repo.run_with(&["open"], &[("CI", &ci)]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let path = ran.stdout.lines().nth(1).expect("the path of the page");
    let page = fs::read_to_string(path).expect("the page");
    (ran, page)
}

#[test]
fn an_older_map_gives_the_note_of_check_and_the_page_its_version() {
    let repo = mapped(true);
    let (ran, page) = open_out(&repo, &[], &[]);
    assert!(
        ran.stderr.contains(&format!("ikarita: {}\n", note())),
        "{}",
        ran.stderr
    );
    assert!(page.contains(META), "the page of the mode file");
    let (ran, page) = open_local(&repo);
    assert!(ran.stderr.contains(&note()), "{}", ran.stderr);
    assert!(page.contains(META), "the page of the mode local");
    // The JSON result carries the note in `warnings`, as `check` does.
    let (ran, _) = open_out(&repo, &["--json"], &[]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let warnings = document["open"]["warnings"].as_array().expect("warnings");
    let found = warnings
        .iter()
        .find(|warning| warning["code"] == "map-older")
        .expect("the note map-older");
    assert_eq!(found["message"], note().as_str());
    // The snapshot, which `Share` sends, does not hold the version.
    let start = page.find("id=\"ikarita-data\">").expect("the data block");
    assert!(!page[start..].contains("0.0.1"));
}

#[test]
fn the_same_version_and_no_map_give_no_note() {
    for repo in [mapped(false), TestRepo::with_example("example-shop")] {
        let (ran, page) = open_out(&repo, &[], &[]);
        assert!(!ran.stderr.contains("map-older") && !ran.stderr.contains("was made by"));
        assert!(!page.contains("<meta name=\"ikarita-map-older\""));
        let (ran, _) = open_out(&repo, &["--json"], &[]);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        let warnings = document["open"]["warnings"].as_array().expect("warnings");
        assert!(
            warnings
                .iter()
                .all(|warning| warning["code"] != "map-older")
        );
    }
}

#[test]
fn a_build_from_source_gives_no_note_for_an_older_map() {
    // A build from source keeps an older version, so for it the map is
    // not older, as for `check` (11c, "The builds").
    let repo = mapped(true);
    let source = OsString::from("0");
    let (ran, page) = open_out(&repo, &[], &[(RELEASE_VARIABLE, &source)]);
    assert!(!ran.stderr.contains("was made by"), "{}", ran.stderr);
    assert!(!page.contains("<meta name=\"ikarita-map-older\""));
    let check = repo.run_with(&["check"], &[(RELEASE_VARIABLE, &source)]);
    assert!(!check.stderr.contains("was made by"), "{}", check.stderr);
}
