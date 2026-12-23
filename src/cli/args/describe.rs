//! The arguments of `describe` (29b, D521): a part and a text, or one option that says what to do.

use ikarita_model::NAME;

use crate::errors::ErrorMessage;
use crate::messages::{cannot_go_with, describe_text_missing, describe_usage};

/// The arguments of `describe` (29b).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Describe {
    pub act: Act,
    pub part: Option<String>,
    pub text: Option<String>,
    pub by: Option<String>,
    pub dry_run: bool,
    pub json: bool,
}

/// What `describe` does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    #[default]
    Write,
    Remove,
    Stale,
    Import,
    Prune,
}

/// `usage`: a third argument of `describe`.
pub(super) fn too_many(word: &str) -> ErrorMessage {
    describe_usage(&format!(
        "\"{NAME} describe\" takes a part and one text, and got '{word}' too; put the text in quotes"
    ))
}

/// The arguments of `describe` (29b): `seen` are the options with no
/// value; then the part, the text and the value of `--by`.
///
/// # Errors
///
/// `usage` for words that do not go together.
pub(super) fn describe(
    seen: &[&str],
    (part, text, by): (Option<String>, Option<String>, Option<String>),
) -> Result<Describe, ErrorMessage> {
    let acts: Vec<(&str, Act)> = [
        ("--remove", Act::Remove),
        ("--stale", Act::Stale),
        ("--import", Act::Import),
        ("--prune", Act::Prune),
    ]
    .into_iter()
    .filter(|(option, _)| seen.contains(option))
    .collect();
    let not_with = |one, two| Err(cannot_go_with("describe", one, two));
    if let [(one, _), (two, _), ..] = acts[..] {
        return not_with(one, two);
    }
    let (option, act) = acts.first().copied().unwrap_or(("", Act::Write));
    let one_part = matches!(act, Act::Write | Act::Remove);
    if one_part && part.is_none() {
        return Err(describe_usage("\"describe\" needs a part"));
    }
    if !one_part && part.is_some() {
        return not_with(option, "a part");
    }
    if act == Act::Write && text.is_none() {
        return Err(describe_text_missing());
    }
    if act != Act::Write && text.is_some() {
        return not_with(option, "a text");
    }
    if act != Act::Write && by.is_some() {
        return not_with(option, "--by");
    }
    if act == Act::Stale && seen.contains(&"--dry-run") {
        return not_with(option, "--dry-run");
    }
    Ok(Describe {
        act,
        part,
        text,
        by,
        dry_run: seen.contains(&"--dry-run"),
        json: seen.contains(&"--json"),
    })
}
