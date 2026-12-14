//! The defects of the review of step 14: a stale record of a merge and a
//! fast-forward (D120), a hooks folder that is a symbolic link, a kept
//! hook that dispatches on its own name, an older kept hook, the repair
//! after `git commit <paths>` with an untracked file, and one line of
//! `tool-older` for each commit.

use std::fs;
use std::os::unix::fs::symlink;

use super::support::{Fresh, hook_file, line_with, write_script};

/// A branch `side` that adds a module, and `main` that adds a module of
/// the binary: a merge of the two changes the map.
fn two_branches() -> Fresh {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    fresh
}

#[test]
fn a_stale_record_never_replaces_a_fast_forward() {
    let fresh = two_branches();
    let record = fresh.root().join(".git/ikarita-merge");
    // A merge that a commit-msg hook stops after pre-merge-commit.
    write_script(&hook_file(&fresh, "commit-msg"), "exit 1");
    assert_ne!(fresh.git_ran(&["merge", "--no-edit", "side"]).code, Some(0));
    assert!(record.is_file());
    fresh.git(&["merge", "--abort"]);
    fs::remove_file(hook_file(&fresh, "commit-msg")).expect("a delete");
    // The same merge, made with no hook in another branch, as a fetch
    // gives it: the same first parent and the same tree.
    fresh.git(&["checkout", "-q", "-b", "fetched"]);
    fresh.git(&[
        "-c",
        "core.hooksPath=/dev/null",
        "merge",
        "-q",
        "--no-edit",
        "side",
    ]);
    let fetched = fresh.rev("HEAD");
    fresh.git(&["checkout", "-q", "main"]);
    let ran = fresh.git_ran(&["merge", "--ff-only", "fetched"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.stderr.contains("was added"), "{}", ran.stderr);
    assert_eq!(fresh.rev("HEAD"), fetched);
    assert!(!record.exists());
}

#[test]
fn a_stale_record_is_deleted_by_the_next_commit() {
    let fresh = two_branches();
    let record = fresh.root().join(".git/ikarita-merge");
    write_script(&hook_file(&fresh, "commit-msg"), "exit 1");
    assert_ne!(fresh.git_ran(&["merge", "--no-edit", "side"]).code, Some(0));
    fresh.git(&["merge", "--abort"]);
    fs::remove_file(hook_file(&fresh, "commit-msg")).expect("a delete");
    assert!(record.is_file());
    fresh.repo.write("notes.txt", "a note\n");
    fresh.commit("notes");
    assert!(!record.exists());
}

#[test]
fn a_hooks_folder_that_is_a_symbolic_link_gets_no_write() {
    let fresh = Fresh::bare();
    let outside = fresh.repo.folder().join("outside-hooks");
    fs::create_dir_all(&outside).expect("a folder");
    let hooks = fresh.root().join(".git/hooks");
    fs::remove_dir_all(&hooks).expect("a delete of the samples");
    symlink(&outside, &hooks).expect("a link");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "were not installed"),
        "ikarita: the git hooks were not installed: .git/hooks: it is a symbolic link."
    );
    assert!(fs::read_dir(&outside).expect("a folder").next().is_none());
}

#[test]
fn a_kept_dispatcher_still_sees_its_own_name() {
    for linked in [true, false] {
        let fresh = Fresh::bare();
        let hooks = fresh.root().join(".git/hooks");
        let body = "if [ \"$(basename \"$0\")\" = pre-commit ]; then echo blocked >&2; exit 1; fi";
        if linked {
            write_script(&hooks.join("dispatch"), body);
            symlink("dispatch", hooks.join("pre-commit")).expect("a link");
        } else {
            write_script(&hooks.join("pre-commit"), body);
        }
        let ran = fresh.tool(&["map"]);
        assert_eq!(
            line_with(&ran.stderr, "kept the hook"),
            "ikarita: kept the hook pre-commit that was there; it runs first, as before-ikarita/pre-commit."
        );
        let kept = hooks.join("before-ikarita/pre-commit");
        let meta = fs::symlink_metadata(&kept).expect("the kept hook");
        assert_eq!(meta.is_symlink(), linked);
        if linked {
            assert_eq!(
                fs::canonicalize(&kept).expect("a target"),
                fs::canonicalize(hooks.join("dispatch")).expect("a target")
            );
        }
        fresh.git(&["add", "-A"]);
        let ran = fresh.git_ran(&["commit", "-q", "-m", "map"]);
        assert_ne!(ran.code, Some(0), "linked {linked}");
        assert!(ran.stderr.contains("blocked"), "{}", ran.stderr);
    }
}

#[test]
fn a_hook_kept_by_an_earlier_install_moves_into_the_folder() {
    let fresh = Fresh::new();
    let hooks = fresh.root().join(".git/hooks");
    write_script(&hooks.join("pre-commit.before-ikarita"), "exit 3");
    let before = fs::read(hooks.join("pre-commit.before-ikarita")).expect("a hook");
    // The script of an earlier version of the tool.
    let older = fs::read_to_string(hooks.join("pre-commit"))
        .expect("a script")
        .replace("before-ikarita/pre-commit", "pre-commit.before-ikarita");
    fs::write(hooks.join("pre-commit"), older).expect("a script");
    let ran = fresh.tool(&["check"]);
    line_with(&ran.stderr, "kept the hook pre-commit that was there");
    assert!(!hooks.join("pre-commit.before-ikarita").exists());
    assert_eq!(
        fs::read(hooks.join("before-ikarita/pre-commit")).expect("a hook"),
        before
    );
    fresh.repo.write("notes.txt", "a note\n");
    fresh.git(&["add", "-A"]);
    assert_ne!(
        fresh.git_ran(&["commit", "-q", "-m", "notes"]).code,
        Some(0)
    );
}

#[test]
fn an_older_kept_hook_is_kept_and_does_not_run() {
    let fresh = Fresh::bare();
    let hooks = fresh.root().join(".git/hooks");
    let log = fresh.repo.folder().join("log");
    let first = format!("echo first >> '{}'", log.display());
    write_script(&hooks.join("pre-commit"), &first);
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    // A hook manager writes its hook again, two times.
    for (at, name) in [(1, "second"), (2, "third")] {
        write_script(
            &hooks.join("pre-commit"),
            &format!("echo {name} >> '{}'", log.display()),
        );
        let ran = fresh.tool(&["check"]);
        assert_eq!(
            line_with(&ran.stderr, "older hook"),
            format!(
                "ikarita: kept the older hook pre-commit as .git/hooks/before-ikarita/pre-commit.{at}; it does not run."
            )
        );
    }
    assert_eq!(
        fs::read_to_string(hooks.join("before-ikarita/pre-commit.1")).expect("a hook"),
        format!("#!/bin/sh\n{first}\n")
    );
    // The same hook written again makes no older copy.
    write_script(
        &hooks.join("pre-commit"),
        &format!("echo third >> '{}'", log.display()),
    );
    let ran = fresh.tool(&["check"]);
    assert!(!ran.stderr.contains("older hook"), "{}", ran.stderr);
    assert!(!hooks.join("before-ikarita/pre-commit.3").exists());
    fresh.commit("map");
    assert_eq!(fs::read_to_string(&log).expect("a log"), "third\n");
}

#[test]
fn the_repair_after_a_commit_of_paths_ignores_an_untracked_file() {
    let fresh = Fresh::new();
    fresh
        .repo
        .write("docs/ikarita/notes.txt", "a person wrote it\n");
    let lib = fresh.root().join("src/lib.rs");
    let text = fs::read_to_string(&lib).expect("lib.rs").replacen(
        "//! The notes of the shop staff",
        "//! The notes and the plans of the shop staff",
        1,
    );
    fs::write(&lib, text).expect("lib.rs");
    fresh.git(&["commit", "-q", "-m", "description", "src/lib.rs"]);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "?? docs/ikarita/notes.txt\n");
}

#[test]
fn tool_older_is_one_line_for_each_commit_and_merge() {
    let fresh = two_branches();
    let readme = fresh.root().join("docs/ikarita/README.md");
    let text = fs::read_to_string(&readme).expect("README.md");
    let line = text
        .lines()
        .find(|line| line.starts_with("x-ikarita-version: "))
        .expect("the version")
        .to_owned();
    fs::write(
        &readme,
        text.replace(&line, "x-ikarita-version: \"99.0.0\""),
    )
    .expect("README.md");
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "newer"]);
    fresh.repo.write("notes.txt", "a note\n");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "notes"]);
    assert_eq!(
        ran.stderr.matches("was made by ikarita 99.0.0").count(),
        1,
        "{}",
        ran.stderr
    );
    let ran = fresh.git_ran(&["merge", "-q", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.stderr.matches("was made by ikarita 99.0.0").count(),
        1,
        "{}",
        ran.stderr
    );
}

#[test]
fn the_merge_of_a_signed_tag_is_not_replaced() {
    let fresh = two_branches();
    // A fake gpg: it signs with a fixed text, and each check passes. As
    // the real gpg, it writes another status line before `SIG_CREATED`:
    // git before 2.36 finds `SIG_CREATED` only after a new line.
    let gpg = fresh.repo.folder().join("fake-gpg");
    write_script(
        &gpg,
        "for arg in \"$@\"; do [ \"$arg\" = --verify ] && exit 0; done\ncat > /dev/null\necho '[GNUPG:] BEGIN_SIGNING H8' >&2\necho '[GNUPG:] SIG_CREATED D 1 8 00 1 0' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nfake\\n-----END PGP SIGNATURE-----\\n'",
    );
    fresh.git(&["config", "gpg.program", &gpg.to_string_lossy()]);
    fresh.git(&["config", "user.signingkey", "test-key"]);
    fresh.git(&["tag", "-s", "-m", "a signed tag", "v1", "side"]);
    let ran = fresh.git_ran(&["merge", "--no-ff", "--no-edit", "v1"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let head = fresh.rev("HEAD");
    let commit = fresh.git(&["cat-file", "commit", "HEAD"]);
    assert!(commit.contains("\nmergetag object "), "{commit}");
    assert_eq!(
        line_with(&ran.stderr, "has an old map"),
        format!(
            "ikarita: the commit {} has an old map: it has a mergetag header. Run \"ikarita map\" and commit.",
            &head[..7]
        )
    );
}

#[test]
fn a_kept_link_to_another_kept_hook_still_dispatches() {
    let fresh = Fresh::bare();
    let hooks = fresh.root().join(".git/hooks");
    write_script(
        &hooks.join("pre-commit"),
        "echo \"dispatch $(basename \"$0\")\" >&2",
    );
    symlink("pre-commit", hooks.join("post-merge")).expect("a link");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    let kept = hooks.join("before-ikarita/post-merge");
    assert_eq!(
        fs::read_link(&kept).expect("a link"),
        std::path::Path::new("pre-commit")
    );
    fresh.commit("map");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("notes.txt", "a note\n");
    fresh.commit("notes");
    fresh.git(&["checkout", "-q", "main"]);
    let ran = fresh.git_ran(&["merge", "-q", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.stderr.contains("dispatch post-merge"), "{}", ran.stderr);
}

#[test]
fn a_stale_record_is_deleted_also_where_ikarita_is_not_used() {
    let fresh = Fresh::bare();
    let record = fresh.root().join(".git/ikarita-merge");
    fs::write(&record, "a b c\n").expect("a record");
    let ran = fresh.tool(&["hook", "pre-commit"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert!(!record.exists());
}

#[test]
fn an_identical_broken_link_makes_no_older_copy() {
    let fresh = Fresh::bare();
    let hooks = fresh.root().join(".git/hooks");
    symlink("missing-dispatch", hooks.join("pre-commit")).expect("a link");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    symlink("missing-dispatch", hooks.join("pre-commit.new")).expect("a link");
    fs::rename(hooks.join("pre-commit.new"), hooks.join("pre-commit")).expect("a rename");
    let ran = fresh.tool(&["check"]);
    assert!(!ran.stderr.contains("older hook"), "{}", ran.stderr);
    assert!(fs::symlink_metadata(hooks.join("before-ikarita/pre-commit.1")).is_err());
    assert_eq!(
        fs::read_link(hooks.join("before-ikarita/pre-commit")).expect("a link"),
        std::path::Path::new("../missing-dispatch")
    );
}
