//! The text that a hook of the repository needs (11b, "The check of the
//! hooks"): the line for a hook file and for lefthook and husky, the item
//! of `repos:` for the pre-commit framework, the warning
//! `hook-line-needed` of `hooks` that gives them, and the one short line
//! `hooks-missing` of `map` and `check` (D188).

use ikarita_model::NAME;

use super::{Notice, hook_no_tool};
use crate::setup::search_path::ONLY_OUTSIDE;

/// True for an event after the commit: its line prints no line of a
/// missing tool, so a commit or a merge prints it one time (hook script
/// 4, audit of M2, finding 19).
fn after_commit(event: &str) -> bool {
    matches!(event, "post-commit" | "post-merge")
}

/// The line that a hook of the repository needs for the event (11b): it
/// runs the tool of a folder of the `PATH` that is outside of the repository,
/// else, before a commit,
/// prints the line `hook-no-tool`; it never fails (D73). It is a subshell, so
/// the rest of the hook keeps its `PATH`. It holds no `'`, so it fits in a
/// single-quoted YAML scalar unchanged.
#[must_use]
pub fn hook_line(event: &str) -> String {
    format!("({ONLY_OUTSIDE}; {})", earlier_hook_line(event))
}

/// The line of 0.1.0-alpha.45 and earlier versions: it runs the tool of a
/// folder of the repository too (D1082).
fn earlier_hook_line(event: &str) -> String {
    let run = format!(
        "if command -v {NAME} >/dev/null 2>&1; then {NAME} hook {event} \"$@\" </dev/null || true;"
    );
    if after_commit(event) {
        return format!("{run} fi");
    }
    let no_tool = format!("{NAME}: {}", hook_no_tool()).replace('"', "\\\"");
    format!("{run} else echo \"{no_tool}\" >&2; fi")
}

/// The item of `repos:` in `.pre-commit-config.yaml` for the event (11b):
/// one line of YAML in flow style. The framework splits `entry` into
/// words and runs no shell, so the line goes to `sh -c` as one argument.
#[must_use]
pub fn pre_commit_item(event: &str) -> String {
    item(event, &hook_line(event))
}

/// The item with the line of an earlier version.
#[must_use]
pub fn earlier_pre_commit_item(event: &str) -> String {
    item(event, &earlier_hook_line(event))
}

fn item(event: &str, line: &str) -> String {
    format!(
        "- {{repo: local, hooks: [{{id: {NAME}-{event}, name: {NAME} {event}, entry: sh -c, args: ['{line}'], language: system, pass_filenames: false, always_run: true, verbose: true, stages: [{event}]}}]}}"
    )
}

/// The warning `hook-line-needed` of `hooks` (11b, D121, D188): the
/// event, the file where the text goes, and whether it is the file of the
/// pre-commit framework.
#[must_use]
pub fn hook_line_needed(event: &str, file: &str, pre_commit: bool) -> Notice {
    let what = if pre_commit {
        format!(
            "this item to \"repos:\" in {file}: {}",
            pre_commit_item(event)
        )
    } else {
        format!("this line to {file}: {}", hook_line(event))
    };
    Notice {
        code: "hook-line-needed",
        message: format!(
            "the git hook {event} does not run {NAME}, so the map does not stay current. Add {what}"
        ),
    }
}

/// The warning `hook-line-old` of `hooks` (11b, D1082): the hook runs the
/// tool with the line of an earlier version.
#[must_use]
pub fn hook_line_old(event: &str, file: &str, pre_commit: bool) -> Notice {
    let (what, new) = if pre_commit {
        ("item", pre_commit_item(event))
    } else {
        ("line", hook_line(event))
    };
    Notice {
        code: "hook-line-old",
        message: format!(
            "the git hook {event} has the {what} of an earlier version in {file}. When your PATH has a relative folder or a folder of this repository (npm run adds one), it can run a file of the repository as {NAME}. Put this {what} in its place: {new}"
        ),
    }
}

/// The one short line `hooks-missing` of `map` and `check` (11b, D188):
/// with the folder of the hooks when `hooks` can add the hooks there,
/// else for the hooks of the repository, where a person adds the lines.
#[must_use]
pub fn hooks_missing(folder: Option<&str>) -> Notice {
    let message = match folder {
        Some(folder) => format!(
            "the map does not update at each commit: the git hooks in {folder} do not run {NAME}. Run \"{NAME} hooks\" to add them."
        ),
        None => format!(
            "the map does not update at each commit: the git hooks of this repository do not run {NAME}. Run \"{NAME} hooks\" to see the lines to add."
        ),
    };
    Notice {
        code: "hooks-missing",
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::{hook_line, pre_commit_item};
    use crate::messages::EVENTS;

    #[test]
    fn the_line_fits_a_single_quoted_yaml_scalar_and_a_double_quoted_echo() {
        for event in EVENTS {
            let line = hook_line(event);
            assert!(!line.contains('\''), "{line}");
            assert!(!line.contains('`'), "{line}");
            assert_eq!(line.matches("$@").count(), 1, "{line}");
            assert!(!line.contains("$("), "{line}");
            assert!(pre_commit_item(event).contains(&format!("args: ['{line}']")));
        }
        assert!(hook_line("pre-commit").contains("else echo"));
        assert!(!hook_line("post-merge").contains("echo"));
    }
}
