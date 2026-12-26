//! `comment --on` (37b): the script of the job that writes, as GitHub runs
//! it, with a stand-in for the API of GitHub.

use std::fs;

use super::comment_job::{MARK, bash, library, runner, script};
use super::github::{GitHub, HEAD, TOKEN};

const BOT: (&str, &str) = ("github-actions[bot]", "Bot");

/// What the job that writes did.
struct Posted {
    log: String,
    summary: String,
}

/// Runs the job that writes, with what the job that reads gave it.
fn post(github: &GitHub, state: &str, text: &str) -> Posted {
    let repo = library();
    let folder = runner(&repo, "post");
    fs::create_dir_all(folder.join("comment")).expect("a folder");
    fs::write(folder.join("comment/state"), format!("{state}\n")).expect("the state");
    fs::write(folder.join("comment/text.md"), text).expect("the text");
    let env = [
        ("GH_TOKEN", TOKEN),
        ("NUMBER", "7"),
        ("HEAD", HEAD),
        ("GITHUB_API_URL", &github.origin),
        ("GITHUB_REPOSITORY", "a/shop"),
    ];
    let ran = bash(&folder, &script(&repo, "post"), &env);
    assert_eq!(ran.code, Some(0), "{} {}", ran.stdout, ran.stderr);
    let summary = fs::read_to_string(folder.join("summary.md")).unwrap_or_default();
    for said in [&ran.stdout, &ran.stderr, &summary] {
        assert!(!said.contains(TOKEN), "{said}");
    }
    Posted {
        log: ran.stdout + &ran.stderr,
        summary,
    }
}

fn text(words: &str) -> String {
    format!("{MARK}\n**{words}**\n")
}

fn old() -> String {
    text("old facts")
}

#[test]
fn the_first_run_writes_one_comment_and_the_next_one_updates_it() {
    let github = GitHub::with(&[("a-person", "User", "Looks good.")]);
    let first = text("1 part changed. `$(id)` \"q\" \\ é");
    post(&github, "text", &first);
    assert_eq!(github.comments()[1..], [(2, first)]);
    // The run that made it can be deleted: the job looks only at the comment.
    let next = text("2 parts changed.");
    post(&github, "text", &next);
    assert_eq!(github.comments()[1..], [(2, next)]);
    assert_eq!(github.comments()[0].1, "Looks good.");
}

#[test]
fn of_two_own_comments_one_stays() {
    let old = old();
    let github = GitHub::with(&[
        (BOT.0, BOT.1, &old),
        (BOT.0, BOT.1, &old),
        (BOT.0, BOT.1, &old),
    ]);
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments(), [(1, new)]);
}

#[test]
fn a_comment_of_another_account_or_with_another_start_stays() {
    let old = old();
    let quoted = format!("> {old}");
    let others = [
        ("a-person", "User", &*old),
        // An app of a stranger, and a name that looks the same.
        ("other-app[bot]", "Bot", &old),
        ("github-actions", "User", &old),
        // Another job of this repository.
        (BOT.0, BOT.1, "Coverage: 80 %"),
        (BOT.0, BOT.1, &quoted),
    ];
    let github = GitHub::with(&others);
    let before = github.comments();
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments()[..5], before);
    assert_eq!(github.comments()[5..], [(6, new)]);
    assert_eq!(github.writes(), ["POST /repos/a/shop/issues/7/comments"]);
}

#[test]
fn the_comment_is_found_after_many_others() {
    let old = old();
    let mut all = vec![("a-person", "User", "hello"); 230];
    all.push((BOT.0, BOT.1, &old));
    let github = GitHub::with(&all);
    post(&github, "text", &text("new facts"));
    assert_eq!(github.writes(), ["PATCH /repos/a/shop/issues/comments/231"]);
}

#[test]
fn a_push_with_nothing_to_say_takes_the_old_facts_away() {
    for (state, words) in [
        ("nothing", "**No part of the app changed.**"),
        ("failed", "**ikarita could not read this change: "),
        // The first job reached its time limit: there is no state.
        ("", "**ikarita could not read this change: "),
    ] {
        let github = GitHub::with(&[]);
        post(&github, state, "");
        assert_eq!(github.writes(), [""; 0]);
        let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
        // The text of a run that failed can be a part of one.
        post(&github, state, "half");
        let said = &github.comments()[0].1;
        assert!(said.starts_with(&format!("{MARK}\n{words}")), "{said}");
        assert!(
            said.ends_with("<sub>ikarita, at 1111111.</sub>\n"),
            "{said}"
        );
    }
}

#[test]
fn a_newer_push_keeps_its_own_comment() {
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    github.change(|state| state.head = "7".repeat(40));
    let posted = post(&github, "text", &text("facts of an older push"));
    assert!(posted.log.contains("has a newer commit"));
    assert_eq!(github.writes(), [""; 0]);
}

#[test]
fn an_error_of_the_api_is_a_warning_with_its_reason() {
    for (method, status, words) in [
        ("GET", 404, "GitHub answered 404 to GET"),
        ("POST", 403, "does not let this job write a comment (403)"),
        ("POST", 502, "GitHub answered 502 to POST"),
    ] {
        let github = GitHub::with(&[]);
        github.change(|state| state.errors = vec![(method, status, 1)]);
        let posted = post(&github, "text", &text("facts"));
        assert!(posted.log.starts_with("::warning::"), "{}", posted.log);
        assert!(posted.summary.contains(words), "{}", posted.summary);
        // A second POST could make a second comment.
        assert!(github.comments().is_empty());
        assert!(github.writes().len() < 2);
    }
    // Only one bad moment: the job asks again.
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    github.change(|state| state.errors = vec![("GET", 503, 1), ("PATCH", 502, 1)]);
    let new = text("new facts");
    post(&github, "text", &new);
    assert_eq!(github.comments(), [(1, new)]);
}

#[test]
fn no_answer_of_the_api_is_a_warning() {
    let mut github = GitHub::with(&[]);
    // Nothing listens on this port.
    github.origin = "http://127.0.0.1:1".to_owned();
    let posted = post(&github, "text", &text("facts"));
    assert!(posted.summary.contains("GitHub answered 000 to GET"));
}

#[test]
fn a_text_over_the_limit_of_github_is_only_in_the_summary() {
    let github = GitHub::with(&[(BOT.0, BOT.1, &old())]);
    let most = text(&"é".repeat(65_536 - text("").chars().count()));
    post(&github, "text", &most);
    // Compared with no print of the long text.
    assert!(github.comments() == [(1, most.clone())]);
    post(&github, "text", &format!("{most}é"));
    let said = &github.comments()[0].1;
    assert!(
        said.contains("**The text is too long for a comment: "),
        "{said}"
    );
}

#[test]
fn a_text_that_the_job_could_not_find_again_is_not_written() {
    let github = GitHub::with(&[]);
    let posted = post(&github, "text", "@everyone\n");
    assert!(posted.summary.contains("does not start with the mark"));
    assert_eq!(github.writes(), [""; 0]);
}
