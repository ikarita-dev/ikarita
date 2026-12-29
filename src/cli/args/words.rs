//! The options of each command, and the usage errors that only the parse
//! of the arguments gives (10a, 10d).

use ikarita_model::NAME;

use super::Topic;
use crate::errors::ErrorMessage;
use crate::messages::cannot_go_with;

/// The options that a command takes with no value.
pub(super) fn options(topic: Topic) -> &'static [&'static str] {
    match topic {
        Topic::Map => &["--dry-run", "--no-skill", "--no-agents", "--json"],
        Topic::Check | Topic::Open | Topic::Unshare | Topic::Hooks => &["--json"],
        Topic::Comment => &["--on", "--link", "--short", "--json"],
        Topic::Describe => &[
            "--remove",
            "--stale",
            "--import",
            "--prune",
            "--dry-run",
            "--json",
        ],
        Topic::Share => &["--list", "--json"],
        Topic::Skill => &["--print", "--json"],
        Topic::Tool | Topic::Hook => &[],
    }
}

/// The options that a command takes with a value, each with the example
/// of its value in the message of a missing value (10d); `{name}` stands
/// for the name of the tool.
pub(super) fn valued(topic: Topic) -> &'static [(&'static str, &'static str)] {
    match topic {
        Topic::Skill => &[("--dir", "~/.config/example-tool/skills")],
        Topic::Open => &[
            ("--since", "HEAD~1"),
            ("--out", "map.html"),
            ("--service", "https://{name}.dev"),
        ],
        Topic::Share => &[
            ("--days", "7"),
            ("--service", "https://{name}.dev"),
            ("--since", "HEAD~1"),
        ],
        Topic::Comment => &[
            ("--since", "origin/main"),
            ("--service", "https://{name}.dev"),
        ],
        Topic::Check => &[("--base", "HEAD~1"), ("--descriptions", "warn")],
        Topic::Describe => &[("--by", "claude-code/claude-opus-5-5")],
        Topic::Map | Topic::Tool | Topic::Hook | Topic::Hooks | Topic::Unshare => &[],
    }
}

/// `usage`: a second argument of `unshare`.
pub(super) fn too_many_targets(word: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("\"{NAME} unshare\" takes one link or identifier and got '{word}'"),
        &format!("Put a link in single quotes. Run \"{NAME} unshare --help\"."),
        Vec::new(),
    )
}

/// `usage`: `comment --on` writes a file, so an option of the text cannot go
/// with it (37b).
pub(super) fn only_on(on: bool, since: bool, short: bool) -> Result<(), ErrorMessage> {
    let given = [("--since", since), ("--short", short)];
    match given.into_iter().find(|(_, given)| on && *given) {
        Some((other, _)) => Err(cannot_go_with("comment", "--on", other)),
        None => Ok(()),
    }
}

/// `usage`: `comment --service` says where the link goes, so it needs one
/// (37b).
pub(super) fn only_with_link(link: bool, service: bool) -> Result<(), ErrorMessage> {
    if link || !service {
        return Ok(());
    }
    Err(ErrorMessage::new(
        "usage",
        "--service needs --link",
        &format!("Run \"{NAME} comment --help\"."),
        Vec::new(),
    ))
}
