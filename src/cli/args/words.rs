//! The options of each command, and the usage errors that only the parse
//! of the arguments gives (10a, 10d).

use ikarita_model::NAME;

use super::Topic;
use crate::errors::ErrorMessage;

/// The options that a command takes with no value.
pub(super) fn options(topic: Topic) -> &'static [&'static str] {
    match topic {
        Topic::Map => &["--dry-run", "--no-skill", "--no-agents", "--json"],
        Topic::Check | Topic::Open | Topic::Template | Topic::Unshare | Topic::Hooks => &["--json"],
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
        Topic::Check => &[("--base", "HEAD~1"), ("--descriptions", "warn")],
        Topic::Describe => &[("--by", "claude-code/claude-opus-5-5")],
        Topic::Template => &[("--text", "'// {description}'")],
        Topic::Map | Topic::Tool | Topic::Hook | Topic::Hooks | Topic::Unshare => &[],
    }
}

/// `usage`: a template that this version does not have.
pub(super) fn unknown_template(word: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("'{word}' is not a description template: use doc, plain, custom or file"),
        &format!("Run \"{NAME} template --help\"."),
        Vec::new(),
    )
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
