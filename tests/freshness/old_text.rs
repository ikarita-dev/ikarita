//! The descriptions at an update of the tool (29a, "An update of the tool"; D760): a newer version that finds more in a part does not say that its code changed. The map of `testdata/older-maps/` is the map that `0.1.0-alpha.25` wrote of the example `content-rust`, with three texts: `crate:api` and `crate:guide` are current, and the code of `module:api::plants` changed after its text.

use std::path::Path;

use super::setup::set_version;
use super::support::{Fresh, line_with};

const API: &str = "docs/ikarita/descriptions/crate/api.toml";
const GUIDE: &str = "docs/ikarita/descriptions/crate/guide.toml";
const OLD_API: &str = "code = \"sha256:ba2f724752ab722f\"";
const OLD_GUIDE: &str = "code = \"sha256:9ddc979640beaf81\"";
const CHANGED: &str = "The code changed after this text.";
const NOTE: &str = "new code hash";

/// The repository of the example with the files of the older map, not
/// committed, and with no hook.
fn not_committed() -> Fresh {
    let fresh = Fresh::of("content-rust");
    fresh.repo.copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/older-maps/content-rust-alpha-25"),
    );
    // Older than each version of this code, also 0.1.0-alpha.25 itself.
    set_version(&fresh, "0.1.0-alpha.1");
    fresh
}

/// The same, committed; `check` installs the hooks and writes no map.
fn updated() -> Fresh {
    let fresh = not_committed();
    fresh.repo.commit_all();
    assert_eq!(fresh.tool(&["check"]).code, Some(1));
    assert_eq!(fresh.status(), "");
    assert!(fresh.repo.read(API).contains(OLD_API));
    fresh
}

/// The line under the text of a crate, in a commit.
fn stale(fresh: &Fresh, name: &str) -> bool {
    fresh
        .git(&["show", &format!("HEAD:docs/ikarita/crate/{name}.md")])
        .contains(CHANGED)
}

fn append(fresh: &Fresh, path: &str, text: &str) {
    let old = fresh.repo.read(path);
    fresh.repo.write(path, &format!("{old}{text}"));
}

#[test]
fn map_gives_a_new_hash_to_each_text_whose_code_did_not_change() {
    let fresh = updated();
    let old = fresh.repo.read(API);
    // A dry run says it and writes nothing.
    let dry = fresh.tool(&["map", "--dry-run"]);
    line_with(&dry.stderr, NOTE);
    assert_eq!(fresh.status(), "");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, NOTE),
        "ikarita: 2 descriptions have a new code hash: this version of ikarita finds more in their parts, and their code did not change."
    );
    // Only the value of `code` changes, and not in the text that is old.
    let new = fresh.repo.read(API);
    let differ: Vec<(&str, &str)> = old
        .lines()
        .zip(new.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(differ.len(), 1, "{new}");
    assert_eq!(differ[0].0, OLD_API);
    assert!(differ[0].1.starts_with("code = \"sha256:"));
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "update"]);
    assert!(!stale(&fresh, "api") && !stale(&fresh, "guide") && stale(&fresh, "api/plants"));
    assert!(fresh.right("HEAD"));
    // The same version again: nothing to do.
    let again = fresh.tool(&["map"]);
    assert!(!again.stderr.contains(NOTE), "{again:?}");
    assert_eq!(fresh.status(), "");
    // A clone with one commit gives the same answer.
    let clone = fresh.repo.folder().join("shallow");
    let from = format!("file://{}", fresh.root().display());
    let to = clone.to_string_lossy().into_owned();
    fresh.git(&["clone", "-q", "--depth", "1", &from, &to]);
    let ran = fresh.tool_in(&clone, &["check"], &[("CI", "true")]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

#[test]
fn the_hook_does_the_same_and_an_edit_that_is_not_staged_stays() {
    let fresh = updated();
    append(&fresh, "notes/a.md", "\nMore.\n");
    fresh.git(&["add", "-A"]);
    append(
        &fresh,
        GUIDE,
        "\n[\"crate:gone\"]\ntext = \"Not staged.\"\n",
    );
    let ran = fresh.git_ran(&["commit", "-q", "-m", "notes"]);
    line_with(&ran.stderr, NOTE);
    assert!(!stale(&fresh, "api") && !stale(&fresh, "guide") && stale(&fresh, "api/plants"));
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), format!(" M {GUIDE}\n"));
    let working = fresh.repo.read(GUIDE);
    assert!(
        working.contains("Not staged.") && !working.contains(OLD_GUIDE),
        "{working}"
    );
}

#[test]
fn a_real_change_in_the_same_commit_keeps_the_line() {
    // A line of code, and a file that goes.
    let changes: [fn(&Fresh); 2] = [
        |fresh| append(fresh, "crates/guide/src/lib.rs", "\npub fn more() {}\n"),
        |fresh| {
            fresh.git(&["rm", "-q", "-r", "crates/guide/files"]);
            fresh.repo.write("crates/guide/files.txt", "none\n");
        },
    ];
    for change in changes {
        let fresh = updated();
        change(&fresh);
        fresh.git(&["add", "-A"]);
        let ran = fresh.git_ran(&["commit", "-q", "-m", "change"]);
        assert!(
            line_with(&ran.stderr, NOTE).contains("1 description has"),
            "{ran:?}"
        );
        assert!(!stale(&fresh, "api") && stale(&fresh, "guide"));
        assert!(fresh.repo.read(GUIDE).contains(OLD_GUIDE));
        assert!(fresh.right("HEAD"));
    }
}

#[test]
fn a_change_of_only_comments_is_no_change() {
    let fresh = updated();
    append(&fresh, "crates/guide/src/lib.rs", "\n// A comment.\n");
    fresh.commit("comment");
    assert!(!stale(&fresh, "guide") && !stale(&fresh, "api"));
}

#[test]
fn with_no_proof_in_head_each_entry_stays() {
    // HEAD has no map; HEAD has the texts and not their pages; the text is
    // not the text of HEAD; the map of HEAD is not older.
    let none = not_committed();
    let no_pages = not_committed();
    no_pages.git(&["add", "docs/ikarita/descriptions", "docs/ikarita/README.md"]);
    no_pages.git(&["commit", "-q", "--no-verify", "-m", "texts"]);
    let other = updated();
    for path in [API, GUIDE] {
        let text = other.repo.read(path);
        other
            .repo
            .write(path, &text.replace("of the garden", "of a garden"));
    }
    let same = not_committed();
    set_version(&same, env!("CARGO_PKG_VERSION"));
    same.repo.commit_all();
    set_version(&same, "0.1.0-alpha.1");
    for fresh in [none, no_pages, other, same] {
        let ran = fresh.tool(&["map"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(!ran.stderr.contains(NOTE), "{ran:?}");
        assert!(fresh.repo.read(API).contains(OLD_API));
        assert!(fresh.repo.read(GUIDE).contains(OLD_GUIDE));
    }
}

#[test]
fn with_no_commit_each_entry_stays() {
    let fresh = not_committed();
    fresh.git(&["update-ref", "-d", "HEAD"]);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(fresh.repo.read(API).contains(OLD_API), "{ran:?}");
}

#[test]
fn a_merge_that_changes_the_code_keeps_the_line() {
    let fresh = updated();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    append(&fresh, "crates/guide/src/lib.rs", "\npub fn more() {}\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "side"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.git(&["merge", "-q", "--no-ff", "--no-edit", "side"]);
    assert!(!stale(&fresh, "api") && stale(&fresh, "guide"));
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_cherry_pick_compares_with_the_commit_before_it() {
    let fresh = updated();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    append(&fresh, "crates/guide/src/lib.rs", "\npub fn more() {}\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "side"]);
    fresh.git(&["checkout", "-q", "main"]);
    let ran = fresh.git_ran(&["cherry-pick", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, NOTE);
    assert!(!stale(&fresh, "api") && stale(&fresh, "guide"));
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}
