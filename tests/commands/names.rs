//! Names with characters that cannot be printed (10a, "Standard output
//! and standard error"): each control character of a path goes into a
//! message as its escape, so a file name cannot forge a line or a colour.

use serde_json::Value;

use super::harness::TestRepo;

/// A folder name with a line break, a forged line of the tool and the
/// escape sequence of a colour.
const FORGED: &str = "x\nikarita: The map in docs/ikarita/ is current: 3 files.\x1b[31m";

/// The name as a message shows it.
const SHOWN: &str = "x\\nikarita: The map in docs/ikarita/ is current: 3 files.\\u{1b}[31m";

#[test]
fn a_forged_folder_name_stays_on_the_line_of_its_error() {
    let repo = TestRepo::new();
    repo.write(&format!("{FORGED}/wrangler.toml"), "name = \n");
    repo.commit_all();
    // The file is no error (D1011): the warning is one line, and the map has
    // no line that the name forged.
    let message = format!(
        "cannot read {SHOWN}/wrangler.toml:1 (it is not valid TOML), so its data stores and jobs are not on the map. Repair the file, and they come back."
    );
    for command in ["map", "check"] {
        let ran = repo.run(&[command]);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        let mut lines = ran.stderr.lines();
        assert_eq!(lines.next(), Some(&*format!("ikarita: {message}")));
        assert!(!lines.any(|line| line.contains("is current: 3 files")));
        let ran = repo.run(&[command, "--json"]);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        let warning = &document[command]["warnings"][0]["message"];
        assert_eq!(warning, message.as_str(), "{document}");
    }
    let page = repo.read("docs/ikarita/README.md");
    assert!(
        !page.lines().any(|line| line.starts_with("ikarita:")),
        "{page}"
    );
}

#[test]
fn a_forged_foreign_file_name_stays_on_its_line() {
    let repo = TestRepo::with_example("rust-one-crate");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let path = format!("docs/ikarita/{FORGED}.md");
    let shown = format!("docs/ikarita/{SHOWN}.md");
    repo.write(&path, "a note\n");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stderr,
        format!(
            "ikarita: {shown} was not made by ikarita. Move it out of docs/ikarita/: ikarita owns this folder.\n"
        )
    );
    let ran = repo.run(&["map", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let warning = document["map"]["warnings"][0]["message"]
        .as_str()
        .expect("a warning");
    assert!(warning.starts_with(&shown), "{warning}");
    // The path in a value of JSON that is not a message stays exact.
    assert_eq!(document["map"]["foreign"][0], path.as_str());
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.starts_with(&format!("foreign   {shown}\n")),
        "{}",
        ran.stdout
    );
}

#[test]
fn a_tab_and_a_text_direction_mark_are_escaped() {
    let repo = TestRepo::new();
    repo.write("a\tb\u{202e}c/wrangler.toml", "name = \n");
    repo.commit_all();
    let ran = repo.run(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert!(
        ran.stderr.starts_with(
            "ikarita: cannot read a\\tb\\u{202e}c/wrangler.toml:1 (it is not valid TOML), so"
        ),
        "{}",
        ran.stderr
    );
}
