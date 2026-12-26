//! The messages of the description files and of the command `describe` (29a, 29b, 10d).

use std::collections::BTreeSet;

use ikarita_model::{NAME, Unread};

use super::{Notice, unread_place};
use crate::errors::ErrorMessage;

/// `<path>:<line>`, or the path alone.
fn place(path: &str, line: Option<usize>) -> String {
    line.map_or_else(|| path.to_owned(), |line| format!("{path}:{line}"))
}

/// `descriptions-bad`: a description file that breaks a rule.
#[must_use]
pub fn descriptions_bad(path: &str, line: Option<usize>, reason: &str) -> ErrorMessage {
    ErrorMessage::new(
        "descriptions-bad",
        &format!("{}: {reason}", place(path, line)),
        "Repair the file, then run the command again.",
        Vec::new(),
    )
}

/// `descriptions-key-unknown`: a key of an entry that this version does
/// not know. A newer version may have written it, so it stays.
#[must_use]
pub fn descriptions_key_unknown(path: &str, line: Option<usize>, key: &str) -> Notice {
    Notice {
        code: "descriptions-key-unknown",
        message: format!(
            "{}: this version of {NAME} does not know the key '{key}'. It stays as it is.",
            place(path, line)
        ),
    }
}

/// `description-orphan`: an entry of no part of the map.
#[must_use]
pub fn description_orphan(name: &str, file: &str) -> Notice {
    Notice {
        code: "description-orphan",
        message: format!(
            "{file} describes {name}, which is no part of the map. Run: {NAME} describe --prune"
        ),
    }
}

/// `web/package.json`, or `web/package.json (and 2 more)`.
fn files(first: &str, count: usize) -> String {
    match count {
        0 | 1 => first.to_owned(),
        count => format!("{first} (and {} more)", count - 1),
    }
}

/// `1 description. Its part is not on the map now. Repair the file, and it
/// shows again.`, or the same for more.
fn kept_words(kept: usize) -> String {
    let (count, parts, they) = match kept {
        1 => ("1 description".to_owned(), "Its part is", "it shows"),
        kept => (
            format!("{kept} descriptions"),
            "Their parts are",
            "they show",
        ),
    };
    format!("{count}. {parts} not on the map now. Repair the file, and {they} again.")
}

/// `descriptions-kept`: a manifest cannot be read, so the entries of no part
/// stay (D985). None when each file was read, or no entry is of no part.
#[must_use]
pub fn descriptions_kept(unread: &[Unread], kept: usize) -> Option<Notice> {
    let first = unread.first().filter(|_| kept > 0)?;
    Some(Notice {
        code: "descriptions-kept",
        message: format!(
            "cannot read {}, so {NAME} keeps {}",
            files(&unread_place(first), unread.len()),
            kept_words(kept)
        ),
    })
}

/// `descriptions-kept` for a code file that the map reads only in part. Such
/// a file can stay so for ever, so the line says how to remove the entries.
#[must_use]
pub fn descriptions_kept_partly(partly: &BTreeSet<&str>, kept: usize) -> Option<Notice> {
    let first = partly.first().filter(|_| kept > 0)?;
    Some(Notice {
        code: "descriptions-kept",
        message: format!(
            "cannot read all of {}, so {NAME} keeps {} If a part is really gone, run: {NAME} describe --prune",
            files(first, partly.len()),
            kept_words(kept)
        ),
    })
}

/// `describe-prune-unread`: `--prune` while a reader could not read a file.
#[must_use]
pub fn describe_prune_unread(unread: &[Unread], kept: Vec<String>) -> Option<ErrorMessage> {
    let first = unread.first().filter(|_| !kept.is_empty())?;
    let files = files(&unread_place(first), unread.len());
    Some(ErrorMessage::new(
        "describe-prune-unread",
        &format!("removed nothing: {NAME} cannot read {files}, so these parts can come back"),
        &format!(
            "Repair the file first. To remove one text now, run \"{NAME} describe <name> --remove\" with its name:"
        ),
        kept,
    ))
}

/// `description-moved`: the entry of a renamed part has its new name.
#[must_use]
pub fn description_moved(from: &str, to: &str) -> Notice {
    Notice {
        code: "description-moved",
        message: format!("the description of {from} is now the description of {to}."),
    }
}

/// `description-removed`: the part is gone, and so is its entry.
#[must_use]
pub fn description_removed(from: &str) -> Notice {
    Notice {
        code: "description-removed",
        message: format!("removed the description of {from}: the part is gone."),
    }
}

/// `descriptions-renewed`: the texts whose code did not change, but whose
/// part has more in it for this version (D760).
#[must_use]
pub fn descriptions_renewed(count: usize) -> Notice {
    let (subject, their) = if count == 1 {
        ("1 description has".to_owned(), "its part, and its")
    } else {
        (
            format!("{count} descriptions have"),
            "their parts, and their",
        )
    };
    Notice {
        code: "descriptions-renewed",
        message: format!(
            "{subject} a new code hash: this version of {NAME} finds more in {their} code did not change."
        ),
    }
}

/// `describe-unknown-part`.
#[must_use]
pub fn describe_unknown_part(text: &str) -> ErrorMessage {
    ErrorMessage::new(
        "describe-unknown-part",
        &format!("'{text}' is no part of the map"),
        &format!(
            "Give the path of its file from the root of the repository, or its stable name from its page in docs/{NAME}/."
        ),
        Vec::new(),
    )
}

/// `describe-ambiguous`: a path of two parts or more.
#[must_use]
pub fn describe_ambiguous(text: &str, names: &[String]) -> ErrorMessage {
    ErrorMessage::new(
        "describe-ambiguous",
        &format!("'{text}' is the path of {} parts", names.len()),
        "Give one of these stable names:",
        names.to_vec(),
    )
}

/// `describe-bad-text`: the text breaks a rule, given as a sentence.
#[must_use]
pub fn describe_bad_text(rule: &str) -> ErrorMessage {
    ErrorMessage::new(
        "describe-bad-text",
        "the text cannot be a description",
        rule,
        Vec::new(),
    )
}

/// `describe-by-missing`: an agent or a script must name itself.
#[must_use]
pub fn describe_by_missing() -> ErrorMessage {
    ErrorMessage::new(
        "describe-by-missing",
        "the description needs the name of its writer",
        "Add --by <tool>/<model>, for example --by claude-code/claude-opus-5-5.",
        Vec::new(),
    )
}

/// `describe-bad-by`: the value of `--by` breaks a rule.
#[must_use]
pub fn describe_bad_by(rule: &str) -> ErrorMessage {
    ErrorMessage::new(
        "describe-bad-by",
        &format!("--by {rule}"),
        "Use <tool>/<model> or human:<name>.",
        Vec::new(),
    )
}

/// `describe-text-missing`: a part with no text and no `--remove`.
#[must_use]
pub fn describe_text_missing() -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        "the description has no text",
        &format!("Run: {NAME} describe <part> \"<what it does>\""),
        Vec::new(),
    )
}

/// `usage`: words of `describe` that do not go together.
#[must_use]
pub fn describe_usage(reason: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        reason,
        &format!("Run \"{NAME} describe --help\"."),
        Vec::new(),
    )
}

/// `describe-import-skipped`: a doc comment that cannot be an entry.
#[must_use]
pub fn describe_import_skipped(part: &str, rule: &str) -> Notice {
    Notice {
        code: "describe-import-skipped",
        message: format!("did not import the doc comment of {part}: {rule}"),
    }
}
