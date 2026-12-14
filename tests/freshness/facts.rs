//! Each git fact of 11a ("The git facts that the design uses") is one
//! test, with hooks that only record what git gives them, so that a
//! change of git shows.

use std::fs;

use super::support::{Fresh, write_script};

/// A repository with no map, and a hook for each event that writes a line
/// to `log`: the event, `GIT_INDEX_FILE`, the current folder,
/// `GIT_PREFIX`, `GIT_DIR` and `GIT_WORK_TREE`.
fn recorded() -> Fresh {
    let fresh = Fresh::bare();
    let log = fresh.repo.folder().join("log");
    for event in [
        "pre-commit",
        "pre-merge-commit",
        "post-commit",
        "post-merge",
    ] {
        write_script(
            &fresh.root().join(".git/hooks").join(event),
            &format!(
                "echo \"{event} index=$GIT_INDEX_FILE pwd=$(pwd -P) prefix=$GIT_PREFIX dir=${{GIT_DIR-unset}} tree=${{GIT_WORK_TREE-unset}}\" >> '{}'",
                log.display()
            ),
        );
    }
    fresh
}

/// The lines of the log, and an empty log.
fn take_log(fresh: &Fresh) -> Vec<String> {
    let log = fresh.repo.folder().join("log");
    let text = fs::read_to_string(&log).unwrap_or_default();
    let _ = fs::remove_file(&log);
    text.lines().map(str::to_owned).collect()
}

/// The events of the lines.
fn events(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter_map(|line| line.split(' ').next())
        .collect()
}

#[test]
fn fact_1_the_index_of_each_form_of_commit() {
    let fresh = recorded();
    let git_dir = fresh.root().join(".git");
    fresh.repo.write("a.txt", "a\n");
    fresh.git(&["add", "a.txt"]);
    fresh.git(&["commit", "-q", "-m", "plain"]);
    assert!(take_log(&fresh)[0].contains("index=.git/index "));
    fresh.repo.write("a.txt", "b\n");
    fresh.git(&["commit", "-q", "-a", "-m", "all"]);
    let lock = format!("index={}/index.lock ", git_dir.display());
    assert!(take_log(&fresh)[0].contains(&lock));
    fresh.repo.write("a.txt", "c\n");
    fresh.git(&["commit", "-q", "-m", "paths", "a.txt"]);
    let next = format!("index={}/next-index-", git_dir.display());
    assert!(take_log(&fresh)[0].contains(&next));
    // A `git add` of pre-commit goes into the commit.
    write_script(
        &fresh.root().join(".git/hooks/pre-commit"),
        "echo added > added.txt && git add added.txt",
    );
    fresh.repo.write("a.txt", "d\n");
    fresh.git(&["commit", "-q", "-a", "-m", "with an add"]);
    assert_eq!(
        fresh.git(&["show", "--name-only", "--format=", "HEAD"]),
        "a.txt\nadded.txt\n"
    );
}

#[test]
fn fact_2_and_3_the_real_index_after_paths_and_nothing_staged() {
    let fresh = recorded();
    write_script(
        &fresh.root().join(".git/hooks/pre-commit"),
        "echo x >> added.txt && git add added.txt",
    );
    fresh.repo.write("added.txt", "old\n");
    fresh.repo.write("a.txt", "a\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "first"]);
    fresh.repo.write("a.txt", "b\n");
    fresh.git(&["commit", "-q", "-m", "paths", "a.txt"]);
    // The real index has the old page; the commit has the new one.
    assert_eq!(fresh.git(&["status", "--short"]), "MM added.txt\n");
    // Nothing staged: git runs pre-commit, then stops; the add stays.
    fresh.git(&["add", "added.txt"]);
    assert_eq!(fresh.git(&["status", "--short"]), "");
    let ran = fresh.git_ran(&["commit", "-q", "-m", "nothing"]);
    assert_ne!(ran.code, Some(0));
    assert_eq!(fresh.git(&["status", "--short"]), "M  added.txt\n");
}

#[test]
fn fact_4_and_5_the_hooks_of_a_merge() {
    let fresh = recorded();
    write_script(
        &fresh.root().join(".git/hooks/pre-merge-commit"),
        "echo merge > merge.txt && git add merge.txt",
    );
    fresh.repo.write("a.txt", "a\n");
    fresh.commit("first");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("b.txt", "b\n");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    // A fast-forward runs only post-merge.
    fresh.git(&["checkout", "-q", "-b", "forward"]);
    take_log(&fresh);
    fresh.git(&["merge", "-q", "side"]);
    assert_eq!(events(&take_log(&fresh)), ["post-merge"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write("c.txt", "c\n");
    fresh.commit("main");
    take_log(&fresh);
    fresh.git(&["merge", "-q", "--no-edit", "side"]);
    assert_eq!(events(&take_log(&fresh)), ["post-merge"]);
    // The add of pre-merge-commit is not in the merge commit; it stays
    // staged.
    let merged = fresh.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert!(!merged.contains("merge.txt"), "{merged}");
    assert_eq!(fresh.git(&["status", "--short"]), "A  merge.txt\n");
    // --no-commit and --squash run no commit hook; the commit runs
    // pre-commit.
    fresh.git(&["reset", "-q", "--hard", "HEAD~1"]);
    take_log(&fresh);
    fresh.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    assert!(take_log(&fresh).is_empty());
    fresh.git(&["commit", "-q", "-m", "merged"]);
    assert_eq!(events(&take_log(&fresh)), ["pre-commit", "post-commit"]);
}

#[test]
fn fact_4_pre_merge_commit_runs_before_post_merge() {
    let fresh = recorded();
    fresh.repo.write("a.txt", "a\n");
    fresh.commit("first");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("b.txt", "b\n");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write("c.txt", "c\n");
    fresh.commit("main");
    take_log(&fresh);
    fresh.git(&["merge", "-q", "--no-edit", "side"]);
    let lines = take_log(&fresh);
    // The log of the merge, without the hook of fact 4 above.
    let names = events(&lines);
    assert!(names == ["pre-merge-commit", "post-merge"], "{names:?}");
}

#[test]
fn fact_6_commit_refuses_an_unmerged_path_before_any_hook() {
    let fresh = recorded();
    fresh.repo.write("a.txt", "a\n");
    fresh.commit("first");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("a.txt", "side\n");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write("a.txt", "main\n");
    fresh.commit("main");
    assert_ne!(fresh.git_ran(&["merge", "-q", "side"]).code, Some(0));
    take_log(&fresh);
    assert_ne!(fresh.git_ran(&["commit", "-q", "-m", "x"]).code, Some(0));
    assert!(take_log(&fresh).is_empty());
}

#[test]
fn fact_7_cherry_pick_revert_and_a_sequence() {
    let fresh = recorded();
    fresh.repo.write("a.txt", "a\n");
    fresh.commit("first");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write("b.txt", "b\n");
    fresh.commit("b");
    fresh.repo.write("c.txt", "c\n");
    fresh.commit("c");
    fresh.git(&["checkout", "-q", "main"]);
    take_log(&fresh);
    fresh.git(&["cherry-pick", "side~1"]);
    assert_eq!(events(&take_log(&fresh)), ["post-commit"]);
    fresh.git(&["revert", "--no-edit", "HEAD"]);
    assert_eq!(events(&take_log(&fresh)), ["post-commit"]);
    // During a sequence, the folder `sequencer` exists.
    write_script(
        &fresh.root().join(".git/hooks/post-commit"),
        &format!(
            "test -d .git/sequencer && echo sequencer >> '{}'",
            fresh.repo.folder().join("log").display()
        ),
    );
    fresh.git(&["cherry-pick", "side~1", "side"]);
    assert_eq!(take_log(&fresh), ["sequencer", "sequencer"]);
}

#[test]
fn fact_8_the_folder_of_a_hook_in_a_sub_folder_and_a_second_worktree() {
    let fresh = recorded();
    let top = fresh.root().canonicalize().expect("a folder");
    fresh.repo.write("sub/a.txt", "a\n");
    fresh.git(&["add", "-A"]);
    let output = fresh
        .git_command(&fresh.root().join("sub"), &["commit", "-q", "-m", "sub"])
        .output()
        .expect("git runs");
    assert!(output.status.success());
    let line = &take_log(&fresh)[0];
    assert!(line.contains(&format!("pwd={} ", top.display())), "{line}");
    assert!(line.contains("prefix=sub/ "), "{line}");
    assert!(line.contains("dir=unset tree=unset"), "{line}");
    let second = fresh.repo.folder().join("second");
    let second_text = second.to_string_lossy().into_owned();
    fresh.git(&["worktree", "add", "-q", "-b", "other", &second_text]);
    fs::write(second.join("b.txt"), "b\n").expect("a file");
    for args in [&["add", "b.txt"][..], &["commit", "-q", "-m", "second"]] {
        let output = fresh.git_command(&second, args).output().expect("git runs");
        assert!(output.status.success());
    }
    let line = &take_log(&fresh)[0];
    let real = second.canonicalize().expect("a folder");
    assert!(line.contains(&format!("pwd={} ", real.display())), "{line}");
    let git_dir = format!("dir={}", top.join(".git/worktrees/second").display());
    assert!(line.contains(&git_dir), "{line}");
    assert!(line.ends_with("tree=unset"), "{line}");
}
