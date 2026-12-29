//! The messages about the files that git ignores: a map file, and the
//! code that is therefore not on the map.

use ikarita_git::IgnoreRule;
use ikarita_model::NAME;

use super::Notice;
use crate::errors::ErrorMessage;

/// The note `code-ignored` of `map` and `open` (39d): the files with routes or
/// tables that git ignores. `None` when there is none.
#[must_use]
pub fn code_ignored(paths: &[String]) -> Option<Notice> {
    let (first, more) = paths.split_first()?;
    let (more, end) = match more.len() {
        0 => (String::new(), "it is"),
        1 => (
            " and 1 more file with routes or tables".to_owned(),
            "they are",
        ),
        many => (
            format!(" and {many} more files with routes or tables"),
            "they are",
        ),
    };
    Some(Notice {
        code: "code-ignored",
        message: format!("git ignores {first}{more}, so {end} not on the map."),
    })
}

/// The warning `map-folder-ignored`: git ignores a map file, the path, by
/// the rule.
#[must_use]
pub fn map_folder_ignored(path: &str, rule: &IgnoreRule) -> Notice {
    Notice {
        code: "map-folder-ignored",
        message: format!(
            "git ignores {path} by the rule \"{}\" ({}, line {}), so the map cannot be committed and \"{NAME} check\" does not see it. To commit the map, remove this rule.",
            rule.pattern, rule.file, rule.line
        ),
    }
}

/// The error of `git add` when git ignores a map file, by the rule.
#[must_use]
pub fn add_ignored(path: &str, rule: &IgnoreRule) -> ErrorMessage {
    ErrorMessage::new(
        "git-failed",
        &format!(
            "git ignores {path} by the rule \"{}\" ({}, line {})",
            rule.pattern, rule.file, rule.line
        ),
        "To commit the map, remove this rule.",
        Vec::new(),
    )
}
