//! The CI job file of the comment (37b) at a raise of the version of the
//! map (11c): it gets the new version as the file of the check does.

use super::index::older;
use super::support::Fresh;

const FILE: &str = ".github/workflows/ikarita-comment.yml";

/// A clone with the comment on, and the map and the two files of ikarita
/// 0.0.1.
fn with_comment() -> (Fresh, String) {
    let fresh = Fresh::new();
    let ran = fresh.tool(&["comment", "--on"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let now = fresh.repo.read(FILE);
    let tool = format!("IKARITA_VERSION: \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(now.contains(&tool));
    fresh
        .repo
        .write(FILE, &now.replace(&tool, "IKARITA_VERSION: \"0.0.1\""));
    fresh.git(&["add", FILE]);
    older(&fresh);
    (fresh, now)
}

#[test]
fn map_raises_it_and_names_it_to_commit() {
    let (fresh, now) = with_comment();
    let ran = fresh.tool(&["map"]);
    assert_eq!(fresh.repo.read(FILE), now);
    assert!(ran.stdout.contains(FILE), "{}", ran.stdout);
}

#[test]
fn a_raise_of_the_hook_puts_it_in_the_commit_and_leaves_an_edit_out() {
    let (fresh, now) = with_comment();
    let edit = format!("{}# an edit\n", fresh.repo.read(FILE));
    fresh.repo.write(FILE, &edit);
    fresh.add_module("alpha");
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha", "--", "src"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(fresh.git(&["show", &format!("HEAD:{FILE}")]), now);
    // The index has the file of the commit; only the edit waits.
    assert_eq!(fresh.git(&["diff", "--cached", "--name-only"]), "");
    assert_eq!(fresh.repo.read(FILE), format!("{now}# an edit\n"));
}

#[test]
fn a_repository_with_no_comment_gets_no_file() {
    let fresh = Fresh::new();
    older(&fresh);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(!(ran.stdout + &ran.stderr).contains("comment"));
    assert!(!fresh.repo.root.join(FILE).exists());
}
