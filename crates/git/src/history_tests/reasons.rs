//! The commits between two points with their words and their files (36a).

use std::fs;

use super::super::tests::{Folder, setup};
use super::{commit, empty, git, head};

#[test]
fn the_commits_have_their_words_and_their_files_newest_first() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let base = commit(&repo, "a.rs", "a\n", 1_000);
    fs::write(repo.join("b.rs"), "b\n").expect("a file");
    fs::write(repo.join("a.rs"), "b\n").expect("a file");
    setup(&repo, &["add", "-A"]);
    let message = "Fix the fine\n\nA reader paid two times.\n\n- one\n- two";
    setup(
        &repo,
        &["commit", "-q", "-m", message, "--date=@2000 +0000"],
    );
    let first = head(&repo);
    let second = commit(&repo, "c.rs", "c\n", 3_000);
    let reasons = git(&folder.0)
        .reasons(&repo, &base, &second)
        .expect("the commits");
    assert_eq!(reasons.len(), 2);
    assert_eq!(
        (reasons[0].commit.as_str(), reasons[0].time),
        (second.as_str(), 3_000)
    );
    assert_eq!(
        (reasons[0].subject.as_str(), reasons[0].body.as_str()),
        ("change", "")
    );
    assert_eq!(reasons[1].commit, first);
    assert_eq!(reasons[1].subject, "Fix the fine");
    assert_eq!(reasons[1].body, "A reader paid two times.\n\n- one\n- two");
    assert_eq!(reasons[1].files, ["a.rs", "b.rs"]);
    assert!(!reasons[1].author.is_empty());
    // Up to the point of the map, not up to a newer commit.
    let git = git(&folder.0);
    assert_eq!(git.reasons(&repo, &base, &first).expect("one").len(), 1);
    assert!(
        git.reasons(&repo, &second, &second)
            .expect("none")
            .is_empty()
    );
}

#[test]
fn a_merge_is_not_in_the_list_and_its_commits_are() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let base = commit(&repo, "a.rs", "a\n", 1_000);
    setup(&repo, &["checkout", "-q", "-b", "side"]);
    let side = commit(&repo, "side.rs", "s\n", 2_000);
    setup(&repo, &["checkout", "-q", "-"]);
    let own = commit(&repo, "own.rs", "o\n", 3_000);
    setup(&repo, &["merge", "-q", "--no-ff", "-m", "Merge", "side"]);
    let reasons = git(&folder.0)
        .reasons(&repo, &base, &head(&repo))
        .expect("the commits");
    let mut commits: Vec<_> = reasons
        .iter()
        .map(|reason| reason.commit.as_str())
        .collect();
    commits.sort_unstable();
    let mut both = [side.as_str(), own.as_str()];
    both.sort_unstable();
    assert_eq!(commits, both);
}

#[test]
fn a_hostile_message_or_name_makes_no_false_commit() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let base = commit(&repo, "a.rs", "a\n", 1_000);
    fs::write(repo.join("a\nb \u{1}.rs"), "b\n").expect("a file");
    setup(&repo, &["add", "-A"]);
    let message = format!("\u{1}{0}\n\n\u{1}{0}\n1\nfalse", "a".repeat(40));
    setup(
        &repo,
        &["commit", "-q", "--cleanup=verbatim", "-m", &message],
    );
    let reasons = git(&folder.0)
        .reasons(&repo, &base, &head(&repo))
        .expect("the commits");
    assert_eq!(reasons.len(), 1);
    assert_eq!(reasons[0].commit, head(&repo));
    assert!(reasons[0].body.contains("false"));
    assert_eq!(reasons[0].files, ["a\nb \u{1}.rs"]);
}
