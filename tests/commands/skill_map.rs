//! The skill and the map (10e, "The tests of the skill", 3 and 8): each
//! text that the skill quotes from the map is in the output of the tool
//! for `example-shop`, and `ikarita map` prints the note `skill-outdated`
//! for an installed skill of a different version.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::harness::{TestRepo, with_spec_version};
use super::skill::{agents, claude, home, skill_text, text_of_version};

#[test]
fn the_words_that_the_skill_quotes_are_in_the_output_of_the_tool() {
    let repo = TestRepo::with_example("example-shop");
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let mut pages = String::new();
    for (path, bytes) in repo.map_folder() {
        pages.push_str(&format!("docs/ikarita/{path}\n"));
        pages.push_str(&String::from_utf8(bytes).expect("UTF-8"));
    }
    let text = skill_text();
    for words in [
        "docs/ikarita/README.md",
        "What the map did not look for",
        "Descriptions",
        "Used by",
        "Uses",
        "Inside",
        "Indirect",
        "Code",
        "No description in the code.",
        "exact",
        "approximate",
    ] {
        assert!(pages.contains(words), "the map has {words:?}");
        // 10e lists `Uses`, but the text of 15 does not quote it (it
        // names only "Used by"); the map must still have it.
        if words != "Uses" {
            assert!(text.contains(words), "the skill has {words:?}");
        }
    }
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert!(document["map"]["data"].is_object());
    assert!(text.contains("The key `data` inside `map`"));
    let spec = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/10d-commands-output.md");
    let spec = fs::read_to_string(spec).expect("the spec file");
    let row = spec
        .lines()
        .find(|line| line.starts_with("| `hooks-missing` |"))
        .expect("the row of hooks-missing");
    assert!(row.contains("does not run ikarita"));
    assert!(text.contains("does not run ikarita"));
}

fn put(path: &PathBuf, text: &str) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("the folders");
    fs::write(path, text).expect("a file");
}

fn note(path: &Path, version: &str) -> String {
    format!(
        "ikarita: the skill at {} is for ikarita {version}, and this is ikarita 0.1.0. Run \"ikarita skill\" to update it.",
        path.display()
    )
}

#[test]
fn map_prints_the_note_for_a_skill_of_another_version() {
    let repo = TestRepo::with_example("example-shop");
    fs::create_dir(home(&repo).join(".claude")).expect("the folder");
    put(&claude(&repo), &text_of_version("0.0.9"));
    put(&agents(&repo), &text_of_version("0.2.0"));
    let ran = repo.run(&["map", "--dry-run"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(
        with_spec_version(&ran.stderr),
        format!(
            "{}\n{}\n",
            note(&claude(&repo), "0.0.9"),
            note(&agents(&repo), "0.2.0")
        )
    );
    let ran = repo.run(&["map", "--dry-run", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let warnings = document["map"]["warnings"].as_array().expect("a list");
    assert_eq!(warnings.len(), 2);
    assert_eq!(warnings[0]["code"], "skill-outdated");
    assert_eq!(
        format!(
            "ikarita: {}",
            with_spec_version(warnings[1]["message"].as_str().expect("text"))
        ),
        note(&agents(&repo), "0.2.0")
    );
    // The file is not changed: no command updates the skill by itself.
    assert_eq!(
        fs::read_to_string(agents(&repo)).expect("the file"),
        text_of_version("0.2.0")
    );
}

#[test]
fn map_prints_no_note_for_the_same_version_or_a_foreign_file() {
    let repo = TestRepo::with_example("example-shop");
    fs::create_dir(home(&repo).join(".claude")).expect("the folder");
    put(&claude(&repo), &skill_text());
    put(
        &agents(&repo),
        "---\nname: ikarita\n---\nMine, version 0.0.1.\n",
    );
    let ran = repo.run(&["map", "--dry-run"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    // Not in a folder of --dir: the tool does not know it.
    let other = repo.folder().join("tmp/skills/ikarita/SKILL.md");
    put(&other, &text_of_version("0.0.9"));
    fs::remove_file(claude(&repo)).expect("the file");
    let ran = repo.run(&["map", "--dry-run"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
}

#[test]
fn check_prints_no_note() {
    let repo = TestRepo::with_example("example-shop");
    put(&agents(&repo), &text_of_version("0.0.9"));
    let ran = repo.run(&["check"]);
    assert!(!ran.stderr.contains("skill"), "{}", ran.stderr);
}
