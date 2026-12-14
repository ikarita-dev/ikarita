//! Each row of the table of git events of 11a ("Which git events give a
//! right map") is one test: it makes the event, then checks that the map
//! of the new commit is the map of its code (or that it is not, for the
//! rows of the guard), and the output of `git status --short`.

use std::fs;

use super::support::{Fresh, line_with};

#[test]
fn commit_and_commit_all_and_commit_include() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
    fresh.add_module("beta");
    fresh.git(&["add", "src/beta.rs"]);
    fresh.git(&["commit", "-q", "-a", "-m", "beta"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
    fresh.add_module("gamma");
    fresh.git(&["add", "src/gamma.rs"]);
    fresh.git(&["commit", "-q", "-i", "src/lib.rs", "-m", "gamma"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn commit_of_paths_with_a_new_page_repairs_the_real_index() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "src/alpha.rs"]);
    fresh.git(&["commit", "-q", "-m", "alpha", "src/lib.rs", "src/alpha.rs"]);
    assert!(fresh.right("HEAD"));
    // The new page is in the real index: no `D ` and no `??`.
    assert_eq!(fresh.status(), "");
    // A commit with no hook does not delete the page.
    fresh.repo.write("notes.txt", "a note\n");
    fresh.git(&["add", "notes.txt"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "notes"]);
    let pages = fresh.git(&["ls-tree", "-r", "--name-only", "HEAD", "docs/ikarita"]);
    assert!(
        pages.contains("docs/ikarita/crate/shop-notes/alpha.md"),
        "{pages}"
    );
    assert!(fresh.right("HEAD"));
}

#[test]
fn commit_of_paths_repairs_the_real_index() {
    let fresh = Fresh::new();
    // A new description changes pages that exist (11a, fact 2).
    let lib = fresh.root().join("src/lib.rs");
    let text = fs::read_to_string(&lib).expect("lib.rs").replacen(
        "//! The notes of the shop staff",
        "//! The notes and the plans of the shop staff",
        1,
    );
    fs::write(&lib, text).expect("lib.rs");
    fresh.git(&["commit", "-q", "-m", "description", "src/lib.rs"]);
    assert!(fresh.right("HEAD"));
    // Without the repair of post-commit, each page that the hook changed
    // shows `MM` (fact 2).
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_partial_commit_gets_the_map_of_its_content() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "src/lib.rs", "src/alpha.rs"]);
    fresh.add_module("beta");
    fresh.git(&["commit", "-q", "-m", "alpha only"]);
    // The commit has alpha and its map; beta is not committed.
    assert!(fresh.right("HEAD"));
    let pages = fresh.git(&["ls-tree", "-r", "--name-only", "HEAD", "docs/ikarita"]);
    assert!(
        pages.contains("alpha.md") && !pages.contains("beta.md"),
        "{pages}"
    );
}

#[test]
fn amend() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--amend", "-m", "map and alpha"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn commit_in_a_sub_folder_and_in_a_second_worktree() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let sub = fresh.root().join("src");
    let ran = fresh
        .git_command(&sub, &["commit", "-q", "-m", "alpha"])
        .output();
    assert!(ran.expect("git runs").status.success());
    assert!(fresh.right("HEAD"));
    let second = fresh.repo.folder().join("second");
    let second_text = second.to_string_lossy().into_owned();
    fresh.git(&["worktree", "add", "-q", "-b", "other", &second_text]);
    fs::write(second.join("src/delta.rs"), "//! Delta.\n").expect("a file");
    let lib = second.join("src/lib.rs");
    let text = fs::read_to_string(&lib).expect("lib.rs") + "pub mod delta;\n";
    fs::write(&lib, text).expect("lib.rs");
    for (folder, args) in [
        (second.clone(), &["add", "-A"][..]),
        (second.join("src"), &["commit", "-q", "-m", "delta"][..]),
    ] {
        let output = fresh.git_command(&folder, args).output().expect("git runs");
        assert!(output.status.success(), "{output:?}");
    }
    assert!(fresh.right("other"));
}

#[test]
fn nothing_staged_with_an_old_map_keeps_the_map_staged() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "old map"]);
    assert!(!fresh.right("HEAD"));
    // Git runs pre-commit, then stops: nothing to commit (fact 3).
    let ran = fresh.git_ran(&["commit", "-q", "-m", "nothing"]);
    assert_ne!(ran.code, Some(0));
    let status = fresh.status();
    assert!(
        status.contains("A  docs/ikarita/crate/shop-notes/alpha.md\n"),
        "{status}"
    );
    fresh.repo.write("notes.txt", "a note\n");
    fresh.git(&["add", "notes.txt"]);
    fresh.git(&["commit", "-q", "-m", "next"]);
    assert!(fresh.right("HEAD"));
}

#[test]
fn an_aborted_commit_leaves_the_pages_written() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", ""]);
    assert_ne!(ran.code, Some(0));
    assert!(
        fresh
            .root()
            .join("docs/ikarita/crate/shop-notes/alpha.md")
            .exists()
    );
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    assert!(fresh.right("HEAD"));
}

#[test]
fn no_verify_gives_an_old_map_and_the_next_commit_repairs_it() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "alpha"]);
    assert!(!fresh.right("HEAD"));
    fresh.repo.write("notes.txt", "a note\n");
    fresh.git(&["add", "notes.txt"]);
    fresh.git(&["commit", "-q", "-m", "notes"]);
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_merge_with_two_parents_is_replaced() {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    let before = fresh.rev("HEAD");
    let ran = fresh.git_ran(&["merge", "-q", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let line = line_with(&ran.stderr, "was added to the commit");
    assert!(
        line.starts_with("ikarita: the map was added to the commit "),
        "{line}"
    );
    assert!(line.ends_with(&format!("; it is now {}.", &fresh.rev("HEAD")[..7])));
    assert_eq!(fresh.rev("HEAD^1"), before);
    assert_eq!(fresh.rev("HEAD^2"), fresh.rev("side"));
    assert_eq!(
        fresh.git(&["log", "-1", "--format=%s"]),
        "Merge branch 'side'\n"
    );
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_fast_forward_and_a_merge_with_no_verify() {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    fresh.git(&["checkout", "-q", "main"]);
    let ran = fresh.git_ran(&["merge", "-q", "side"]);
    assert_eq!(ran.code, Some(0));
    assert!(!ran.stderr.contains("was added"), "{}", ran.stderr);
    assert_eq!(fresh.rev("HEAD"), fresh.rev("side"));
    assert!(fresh.right("HEAD"));
    // A merge with --no-verify: no record, an old map; the guard.
    fresh.git(&["checkout", "-q", "-b", "third", "HEAD~1"]);
    fresh.add_bin_module("beta");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "beta"]);
    fresh.git(&["merge", "-q", "--no-verify", "--no-edit", "side"]);
    assert!(!fresh.right("HEAD"));
}

#[test]
fn a_merge_with_a_conflict_in_the_code_resolved_then_commit() {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("notes.txt", "side\n");
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write("notes.txt", "main\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "notes"]);
    assert_ne!(
        fresh.git_ran(&["merge", "-q", "--no-edit", "side"]).code,
        Some(0)
    );
    fresh.repo.write("notes.txt", "both\n");
    fresh.git(&["add", "notes.txt"]);
    fresh.git(&["commit", "-q", "--no-edit"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn merge_no_commit_and_squash_then_commit() {
    for options in [&["--no-ff", "--no-commit"][..], &["--squash"][..]] {
        let fresh = Fresh::new();
        fresh.git(&["checkout", "-q", "-b", "side"]);
        fresh.add_module("alpha");
        fresh.git(&["add", "-A"]);
        fresh.git(&["commit", "-q", "-m", "alpha"]);
        fresh.git(&["checkout", "-q", "main"]);
        fresh.add_bin_module("beta");
        fresh.commit("beta");
        let mut args = vec!["merge", "-q"];
        args.extend(options);
        args.push("side");
        fresh.git(&args);
        fresh.git(&["commit", "-q", "-m", "merged"]);
        assert!(fresh.right("HEAD"), "{options:?}");
        assert_eq!(fresh.status(), "", "{options:?}");
    }
}
