//! `ikarita check` (10b, 10e "check"): exit 0 on a fresh map, exit 1 for
//! each group and with no map yet, exit 2 when it cannot run, and no
//! change of the working folder or of the index.

use std::fs;

use serde_json::Value;

use super::harness::{ONE_NAME, TestRepo};
use super::map::expected_map;
use super::messages::assert_error;

fn mapped() -> TestRepo {
    let repo = TestRepo::with_example("example-shop");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo
}

#[test]
fn a_fresh_map_is_current() {
    let repo = mapped();
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(
        ran.stdout,
        "The map in docs/ikarita/ is current: 34 files.\n"
    );
    assert_eq!(ran.stderr, "");
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(0));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["check"];
    assert_eq!(result["current"], true);
    assert_eq!(result["noMap"], false);
    assert_eq!(result["counts"]["same"], 34);
    assert_eq!(result["files"], Value::Array(Vec::new()));
    assert_eq!(result["version"]["map"], env!("CARGO_PKG_VERSION"));
    assert_eq!(result["version"]["tool"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn each_group_fails() {
    let repo = mapped();
    let readme = repo.read("docs/ikarita/README.md");
    repo.write("docs/ikarita/README.md", &format!("{readme}edited\n"));
    fs::remove_file(repo.root.join("docs/ikarita/crate/shop-core/stock.md")).expect("a removal");
    repo.write(
        "docs/ikarita/crate/old.md",
        "---\ntype: Part\nx-ikarita-format: \"1\"\n---\n",
    );
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert_eq!(
        ran.stdout,
        "different docs/ikarita/README.md\n\
         extra     docs/ikarita/crate/old.md\n\
         missing   docs/ikarita/crate/shop-core/stock.md\n\
         foreign   docs/ikarita/notes.txt\n\
         The map in docs/ikarita/ is not the map of the code: 1 different, 1 missing, 1 extra, 1 foreign.\n\
         Move each foreign file out of docs/ikarita/: ikarita owns this folder.\n\
         Run \"ikarita map\" and commit the result.\n"
    );
    let ran = repo.run(&["check", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let counts = &document["check"]["counts"];
    assert_eq!(
        (
            &counts["different"],
            &counts["missing"],
            &counts["extra"],
            &counts["foreign"]
        ),
        (
            &Value::from(1),
            &Value::from(1),
            &Value::from(1),
            &Value::from(1)
        )
    );
    assert_eq!(counts["same"], 32);
    assert_eq!(document["check"]["current"], false);
}

#[test]
fn a_repository_with_no_map_yet() {
    let repo = TestRepo::with_example("example-shop");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert_eq!(
        ran.stdout,
        "This repository has no map yet (no docs/ikarita/README.md).\nRun \"ikarita map\" and commit the result.\n"
    );
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(1));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["check"];
    assert_eq!(result["noMap"], true);
    assert_eq!(result["current"], false);
    assert_eq!(result["counts"]["missing"], 34);
    assert_eq!(result["counts"]["same"], 0);
    assert_eq!(result["version"]["map"], Value::Null);
    let files = result["files"].as_array().expect("files");
    let expected: Vec<String> = expected_map("example-shop")
        .into_keys()
        .map(|path| format!("docs/ikarita/{path}"))
        .collect();
    let paths: Vec<&str> = files
        .iter()
        .filter_map(|file| file["path"].as_str())
        .collect();
    assert_eq!(paths, expected);
    assert!(files.iter().all(|file| file["group"] == "missing"));
}

#[test]
fn a_reader_error_and_a_newer_map_stop_the_check() {
    let repo = mapped();
    for (path, text) in ONE_NAME {
        repo.write(path, text);
    }
    assert_eq!(repo.run(&["check"]).code, Some(2));
    let repo = mapped();
    let readme = repo.read("docs/ikarita/README.md").replace(
        &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
        "x-ikarita-version: \"999.0.0\"",
    );
    repo.write("docs/ikarita/README.md", &readme);
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(2));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["error"]["code"], "tool-older");
}

#[test]
fn an_older_map_fails_with_a_note() {
    let repo = mapped();
    let readme = repo.read("docs/ikarita/README.md").replace(
        &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
        "x-ikarita-version: \"0.0.1\"",
    );
    repo.write("docs/ikarita/README.md", &readme);
    let ran = repo.run(&["check", "--json"]);
    assert_eq!(ran.code, Some(1));
    let note = format!(
        "the map was made by ikarita 0.0.1, and this is ikarita {}. Run \"ikarita map\" and commit to update the map.",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(ran.stderr, format!("ikarita: {note}\n"));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["check"];
    assert_eq!(result["files"][0]["path"], "docs/ikarita/README.md");
    assert_eq!(result["files"][0]["group"], "different");
    assert_eq!(result["warnings"][0]["code"], "map-older");
    assert_eq!(result["warnings"][0]["message"], note.as_str());
    assert_eq!(result["version"]["map"], "0.0.1");
}

#[test]
fn check_changes_no_byte_of_the_working_folder_and_of_the_index() {
    let repo = mapped();
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    repo.write("crates/shop-core/src/stock.rs", "//! Changed.\n");
    let before = repo.all_files();
    assert_eq!(repo.run(&["check"]).code, Some(1));
    assert_eq!(repo.run(&["check", "--json"]).code, Some(1));
    assert!(repo.all_files() == before, "check changed a file");
}

#[test]
fn a_file_that_git_ignores_is_not_seen() {
    let repo = mapped();
    repo.write(".gitignore", "docs/ikarita/.DS_Store\n");
    repo.write("docs/ikarita/.DS_Store", "x");
    assert_eq!(repo.run(&["check"]).code, Some(0));
    let ran = repo.run(&["map"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert!(repo.root.join("docs/ikarita/.DS_Store").exists());
}

#[test]
fn a_version_of_the_map_that_does_not_parse_is_newer() {
    for version in [
        "01.0.0",
        "0.1.0-",
        "0.1.0-rc.01",
        "99999999999999999999.0.0",
    ] {
        let repo = mapped();
        let readme = repo.read("docs/ikarita/README.md").replace(
            &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
            &format!("x-ikarita-version: \"{version}\""),
        );
        repo.write("docs/ikarita/README.md", &readme);
        repo.write("crates/shop-core/src/stock.rs", "//! Changed.\n");
        let before = repo.all_files();
        for command in ["map", "check"] {
            let ran = repo.run(&[command, "--json"]);
            assert_eq!(ran.code, Some(2), "{version} {command}");
            let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
            assert_eq!(document["error"]["code"], "tool-older");
        }
        assert!(repo.all_files() == before, "a file changed");
    }
}

/// A map version with a pre-release or a build part follows the order of
/// SemVer 2.0 (D157): a newer pre-release stops `check`, and an older
/// pre-release is older. A build part changes nothing in the order: the
/// map is not older, only its README differs from the README of the tool.
#[test]
fn a_map_version_with_a_pre_release_follows_semver() {
    let tool = env!("CARGO_PKG_VERSION");
    for (version, code, warnings) in [
        ("999.0.0-alpha.1".to_owned(), 2, 0),
        ("0.0.1-alpha.1".to_owned(), 1, 1),
        (format!("{tool}+other.build"), 1, 0),
    ] {
        let repo = mapped();
        let readme = repo.read("docs/ikarita/README.md").replace(
            &format!("x-ikarita-version: \"{tool}\""),
            &format!("x-ikarita-version: \"{version}\""),
        );
        repo.write("docs/ikarita/README.md", &readme);
        let ran = repo.run(&["check", "--json"]);
        assert_eq!(ran.code, Some(code), "{version}: {}", ran.stderr);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        if code == 2 {
            assert_eq!(document["error"]["code"], "tool-older", "{version}");
            continue;
        }
        let result = &document["check"];
        assert_eq!(result["version"]["map"], version.as_str());
        assert_eq!(result["files"][0]["path"], "docs/ikarita/README.md");
        let found = result["warnings"].as_array().map_or(0, Vec::len);
        assert_eq!(found, warnings, "{version}: {}", ran.stderr);
        if warnings == 1 {
            assert_eq!(result["warnings"][0]["code"], "map-older");
        }
    }
}

/// A README with CR LF keeps the version rule (11c): a newer version
/// still stops `map` and `check` with `tool-older`.
#[test]
fn a_readme_with_cr_lf_keeps_the_version_rule() {
    let repo = mapped();
    let readme = repo.read("docs/ikarita/README.md");
    let version = format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(readme.contains(&version));
    let newer = readme
        .replace(&version, "x-ikarita-version: \"9.9.9\"")
        .replace('\n', "\r\n");
    repo.write("docs/ikarita/README.md", &newer);
    repo.commit_all();
    for command in ["map", "check"] {
        let ran = repo.run(&[command]);
        assert_eq!(ran.code, Some(2), "{command}: {}", ran.stderr);
        assert!(
            ran.stderr
                .starts_with("ikarita: the map was made by ikarita 9.9.9"),
            "{command}: {}",
            ran.stderr
        );
    }
    assert_eq!(repo.read("docs/ikarita/README.md"), newer);
}

/// A key `x-ikarita-version` that the tool cannot read exactly stops
/// `map` and `check` with `version-unreadable`, which names the line as
/// written: `map` never writes its own version over it, and no install
/// repairs it.
#[test]
fn a_version_line_that_cannot_be_read_exactly_is_unreadable() {
    let version = format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION"));
    let repair = "Write it as one line x-ikarita-version: \"<version>\", with double quotes and nothing else on the line, then run the command again.";
    let one = |line: &str| (line.to_owned(), format!("line 6 is {line}"));
    for (line, places) in [
        one(&format!(
            "x-ikarita-version: '{}'",
            env!("CARGO_PKG_VERSION")
        )),
        one("x-ikarita-version: '9.9.9'"),
        one("x-ikarita-version: 9.9.9"),
        one("x-ikarita-version: \"9.9.9\" # a comment"),
        one("x-ikarita-version : \"9.9.9\""),
        // The key anywhere in a line, in any letter case (10b, step 2).
        one("meta: { x-ikarita-version: \"9.0.0\" }"),
        one("{ x-ikarita-version: \"9.0.0\" }"),
        one("X-IKARITA-VERSION: \"9.0.0\""),
        (
            "? x-ikarita-version\n: \"9.0.0\"".to_owned(),
            "line 6 is ? x-ikarita-version".to_owned(),
        ),
        (
            format!("{version}\nx-ikarita-version: \"9.9.9\""),
            format!("line 6 is {version} and line 7 is x-ikarita-version: \"9.9.9\""),
        ),
    ] {
        let repo = mapped();
        let readme = repo.read("docs/ikarita/README.md");
        assert_eq!(readme.lines().nth(5), Some(version.as_str()));
        let readme = readme.replace(&version, &line);
        repo.write("docs/ikarita/README.md", &readme);
        repo.commit_all();
        let before = repo.all_files();
        let message = format!(
            "the version in docs/ikarita/README.md cannot be read exactly: {places}. {repair}"
        );
        for command in ["map", "check"] {
            let text = repo.run(&[command]);
            let json = repo.run(&[command, "--json"]);
            assert_error(&text, &json, "version-unreadable", &message);
        }
        assert!(repo.all_files() == before, "{line}: a file changed");
        assert_eq!(repo.read("docs/ikarita/README.md"), readme);
    }
}
