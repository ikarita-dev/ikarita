//! The compared point (13a, "The compared point"): the default rule after
//! a commit, a merge and a rebase, a look whose commit is gone, a shallow
//! clone, `--since`, and the words.

use std::fs;

use ikarita::history::{Case, ComparedPoint};

use crate::history::support::{Hist, VERSION, history};

/// 2026-12-10T08:00:00Z.
const TIME: i64 = 1_796_889_600;

fn point(hist: &Hist, since: Option<&str>) -> ComparedPoint {
    let repository = hist.repository();
    history(hist, &repository)
        .compared_point(since)
        .expect("a compared point")
}

fn look(hist: &Hist, time: i64) {
    let repository = hist.repository();
    history(hist, &repository)
        .record_look_at(time)
        .expect("a look");
}

fn change(hist: &Hist, name: &str, date: &str) -> String {
    hist.repo
        .write(&format!("src/{name}.rs"), "//! A change.\n");
    hist.commit(date)
}

#[test]
fn no_commit_and_the_first_commit_have_nothing_to_compare() {
    let hist = Hist::new();
    hist.repo.write("a.txt", "a\n");
    let none = point(&hist, None);
    assert_eq!((none.case, none.commit.as_deref()), (Case::NoCommit, None));
    assert_eq!(
        none.words(false),
        "Nothing to compare: the repository has no commit yet."
    );
    hist.commit("2026-11-01T00:00:00Z");
    let first = point(&hist, None);
    assert_eq!(
        (first.case, first.commit.as_deref()),
        (Case::FirstCommit, None)
    );
    assert_eq!(
        first.words(true),
        "Nothing to compare: HEAD is the first commit."
    );
}

#[test]
fn with_no_look_the_parent_of_head() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let parent = hist.rev("HEAD");
    change(&hist, "a", "2026-11-02T10:00:00Z");
    // The time of the case is the author time of the parent.
    let point = point(&hist, None);
    assert_eq!(point.case, Case::Parent);
    assert_eq!(point.commit.as_deref(), Some(parent.as_str()));
    assert_eq!(point.time, Some(1_793_491_200));
    assert_eq!(
        point.words(false),
        format!(
            "Compared with {}, the parent of HEAD. No earlier look at an older commit of this branch.",
            &parent[..7]
        )
    );
    assert_eq!(
        point.words(true),
        format!(
            "Compared with {}, the parent of HEAD. No earlier look at an older commit of this branch. The map of now includes changes that are not committed.",
            &parent[..7]
        )
    );
}

#[test]
fn after_a_commit_the_last_look_and_two_opens_compare_the_same() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let looked = hist.rev("HEAD");
    look(&hist, TIME);
    change(&hist, "a", "2026-11-02T00:00:00Z");
    let first_open = point(&hist, None);
    assert_eq!(first_open.case, Case::Look);
    assert_eq!(first_open.commit.as_deref(), Some(looked.as_str()));
    assert_eq!(first_open.time, Some(TIME));
    assert_eq!(
        first_open.words(false),
        format!(
            "Compared with {}, your last look on 2026-12-10.",
            &looked[..7]
        )
    );
    // The look of the first open is at HEAD: the second open skips it.
    look(&hist, TIME + 60);
    assert_eq!(point(&hist, None), first_open);
}

#[test]
fn after_a_merge_the_look_before_the_merge() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let base = hist.rev("HEAD");
    look(&hist, TIME);
    hist.repo.git(&["checkout", "-q", "-b", "feature"]);
    change(&hist, "feature", "2026-11-02T00:00:00Z");
    hist.repo.git(&["checkout", "-q", "main"]);
    let main = change(&hist, "main", "2026-11-03T00:00:00Z");
    hist.repo
        .git(&["merge", "-q", "--no-edit", "--no-verify", "feature"]);
    let point_after = point(&hist, None);
    assert_eq!(point_after.case, Case::Look);
    assert_eq!(point_after.commit.as_deref(), Some(base.as_str()));
    // With no look, the first parent: the branch that received the merge.
    fs::remove_file(hist.tool_folder().join("looks")).expect("no looks");
    let parent = point(&hist, None);
    assert_eq!(parent.case, Case::Parent);
    assert_eq!(parent.commit.as_deref(), Some(main.as_str()));
}

#[test]
fn after_a_rebase_the_newest_look_that_is_an_ancestor() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let base = hist.rev("HEAD");
    look(&hist, TIME);
    hist.repo.git(&["checkout", "-q", "-b", "feature"]);
    change(&hist, "feature", "2026-11-02T00:00:00Z");
    look(&hist, TIME + 60);
    hist.repo.git(&["checkout", "-q", "main"]);
    change(&hist, "main", "2026-11-03T00:00:00Z");
    hist.repo.git(&["checkout", "-q", "feature"]);
    hist.repo.git(&["rebase", "-q", "main"]);
    // The look at the old feature commit is not an ancestor any more.
    let point = point(&hist, None);
    assert_eq!(point.case, Case::Look);
    assert_eq!(point.commit.as_deref(), Some(base.as_str()));
    assert_eq!(point.time, Some(TIME));
}

#[test]
fn a_look_whose_commit_is_gone_is_skipped() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let base = hist.rev("HEAD");
    look(&hist, TIME);
    change(&hist, "a", "2026-11-02T00:00:00Z");
    let looks = hist.tool_folder().join("looks");
    let mut text = fs::read_to_string(&looks).expect("the looks");
    text.push_str(&format!("{:040x} 2026-12-11T00:00:00Z\n", 9));
    fs::write(&looks, text).expect("the looks");
    let point = point(&hist, None);
    assert_eq!(point.case, Case::Look);
    assert_eq!(point.commit.as_deref(), Some(base.as_str()));
}

#[test]
fn a_shallow_clone_has_nothing_to_compare() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    change(&hist, "a", "2026-11-02T00:00:00Z");
    let url = format!("file://{}", hist.root().display());
    let clone = hist.repo.folder().join("clone");
    let clone_text = clone.to_string_lossy().into_owned();
    hist.repo
        .git(&["clone", "-q", "--depth", "1", &url, &clone_text]);
    let repository = hist.repository_in(&clone);
    let point = history(&hist, &repository)
        .compared_point(None)
        .expect("a compared point");
    assert_eq!((point.case, point.commit.as_deref()), (Case::Shallow, None));
    assert_eq!(
        point.words(false),
        "Nothing to compare: the parent of HEAD is not in this clone (a shallow clone)."
    );
}

#[test]
fn since_chooses_any_commit_and_reads_no_look() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    look(&hist, TIME);
    let second = change(&hist, "a", "2026-11-02T00:00:00Z");
    let head = point(&hist, Some("HEAD"));
    assert_eq!(head.case, Case::Since);
    assert_eq!(head.commit.as_deref(), Some(second.as_str()));
    assert_eq!(head.since.as_deref(), Some("HEAD"));
    assert_eq!(head.time, Some(1_793_577_600));
    assert_eq!(
        head.words(false),
        format!("Compared with {} (--since HEAD).", &second[..7])
    );
    let short = point(&hist, Some(&first[..9]));
    assert_eq!(short.commit.as_deref(), Some(first.as_str()));
    let ancestor = point(&hist, Some("main~1"));
    assert_eq!(ancestor.commit.as_deref(), Some(first.as_str()));
}

#[test]
fn since_that_is_not_a_commit_stops_with_since_not_commit() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let tree = hist.rev("HEAD^{tree}");
    for revision in ["nothing", "--all", "-x", tree.as_str(), "HEAD~5"] {
        let error = history
            .compared_point(Some(revision))
            .expect_err("not a commit");
        assert_eq!(error.code, "since-not-commit");
        assert_eq!(
            error.message,
            format!("--since \"{revision}\" is not a commit of this repository.")
        );
    }
    assert_eq!(VERSION, "0.0.0-test");
}

#[test]
fn the_compared_value_of_a_snapshot() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    look(&hist, TIME);
    change(&hist, "a", "2026-11-02T00:00:00Z");
    let point = point(&hist, None);
    let json = serde_json::to_string(&point.compared(None)).expect("JSON");
    assert_eq!(
        json,
        format!(
            r#"{{"case":"look","commit":"{first}","time":"2026-12-10T08:00:00Z","since":null,"message":null}}"#
        )
    );
    let failed = point.compared(Some("the map failed"));
    let json = serde_json::to_string(&failed).expect("JSON");
    assert_eq!(
        json,
        format!(
            r#"{{"case":"failed","commit":"{first}","time":"2026-11-01T00:00:00Z","since":null,"message":"the map failed"}}"#
        )
    );
    assert_eq!(
        point.failed_words("the map failed."),
        format!(
            "No change to show: the map of {} could not be made. the map failed.",
            &first[..7]
        )
    );
}
