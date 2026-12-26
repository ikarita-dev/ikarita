//! The reasons of the changes for the page of the local server (36a): the
//! commits since the compared point, with the words of their messages, and
//! the files that are not committed.
//!
//! No snapshot has them, so no shared map and no page in a file can hold a
//! message. The page asks for them after its first picture.

use ikarita_core::map_folder;
use ikarita_git::Reason;
use serde_json::{Value, json};

use crate::commands::now::Now;
use crate::history::time;
use crate::unread_json::unread_words;

/// The answer to `GET /reasons`.
#[must_use]
pub fn reasons(now: &Now) -> Value {
    let base = now.compared.commit.as_deref();
    let head = now.commit.as_ref().map(|commit| commit.id.as_str());
    let commits = match (base, head) {
        (Some(base), Some(head)) => now.history.reasons(base, head),
        _ => Vec::new(),
    };
    let open = now.history.uncommitted().unwrap_or_default();
    let open: Vec<_> = open
        .iter()
        .filter_map(|entry| std::str::from_utf8(&entry.path).ok())
        .collect();
    json!({
        "commits": commits.iter().map(commit_json).collect::<Vec<_>>(),
        "notCommitted": open,
        "unread": unread_words(&now.map.unread),
    })
}

fn commit_json(reason: &Reason) -> Value {
    let map = format!("{}/", map_folder());
    let files: Vec<_> = reason
        .files
        .iter()
        .filter(|path| !path.starts_with(&map))
        .collect();
    json!({
        "commit": reason.commit,
        "day": time::utc_time(reason.time)[..10],
        // A name that is an e-mail address does not show.
        "author": Some(reason.author.trim()).filter(|name| !name.is_empty() && !name.contains('@')),
        "subject": reason.subject,
        "body": own_words(&reason.body),
        "files": files,
    })
}

/// The body without its last lines for programs (`Signed-off-by: ...`) and
/// without the block of data of a bot, which starts with `---`.
fn own_words(body: &str) -> String {
    let body = body.split("\n---\n").next().unwrap_or_default().trim_end();
    let is_trailer = |line: &str| {
        line.split_once(": ").is_some_and(|(key, _)| {
            key.contains('-') && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
    };
    let mut lines: Vec<&str> = body.lines().collect();
    while lines
        .last()
        .is_some_and(|line| line.trim().is_empty() || is_trailer(line))
    {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{commit_json, own_words};
    use ikarita_git::Reason;

    #[test]
    fn the_words_of_a_person_stay_and_the_lines_for_programs_go() {
        let body = "A call used all the balance.\n\nNote: it can happen again.\n\nSigned-off-by: A <a@b.c>\nCo-Authored-By: B <b@b.c>\n";
        assert_eq!(
            own_words(body),
            "A call used all the balance.\n\nNote: it can happen again."
        );
        assert_eq!(own_words("Signed-off-by: A <a@b.c>"), "");
        assert_eq!(
            own_words("Bumps x.\n\n---\nupdated-dependencies:\n- x"),
            "Bumps x."
        );
        // A last line that is a sentence is no line for a program.
        assert_eq!(own_words("Why: it failed."), "Why: it failed.");
    }

    #[test]
    fn a_commit_has_no_e_mail_address_and_no_file_of_the_map() {
        let reason = |author: &str| Reason {
            commit: "c".repeat(40),
            time: 0,
            author: author.to_owned(),
            subject: "s".to_owned(),
            body: String::new(),
            files: vec![
                "src/a.rs".to_owned(),
                format!("docs/{}/README.md", ikarita_model::NAME),
            ],
        };
        let one = commit_json(&reason("A Person"));
        assert_eq!(one["author"], "A Person");
        assert_eq!(one["day"], "1970-01-01");
        assert_eq!(one["files"], serde_json::json!(["src/a.rs"]));
        assert!(commit_json(&reason("a@b.c"))["author"].is_null());
        assert!(commit_json(&reason(" "))["author"].is_null());
    }
}
