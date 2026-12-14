//! The check of the hooks (11b, D121): for each event, the hook file of
//! the repository must be a regular file that the user can run, and the
//! text `<name> hook <event>` must be in it or in the configuration file
//! of its hook manager. Each event that fails gives the warning
//! `hooks-missing`, at each run. A plain search of the bytes, no parse.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ikarita_model::NAME;

use super::install::shown_path;
use crate::messages::{EVENTS, hooks_missing};
use crate::output::Output;
use crate::repository::Repository;

/// The result of the check of the hooks (10d): `hooks` and
/// `hooksMissing`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookState {
    pub hooks: &'static str,
    pub missing: Vec<String>,
}

impl HookState {
    /// No check: in CI, or in a repository that does not use the tool.
    #[must_use]
    pub fn not_checked() -> HookState {
        HookState {
            hooks: "not-checked",
            missing: Vec::new(),
        }
    }
}

/// The configuration files of lefthook, in the order of 11b.
const LEFTHOOK: [&str; 4] = [
    "lefthook.yml",
    "lefthook.yaml",
    ".lefthook.yml",
    ".lefthook.yaml",
];

/// The bytes of a file; a file that cannot be read has none.
fn bytes(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_default()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The configuration files of the hook manager of the hook file, from the
/// root (each one that the search reads), and the one that the warning
/// names; none when no manager is found.
fn manager(
    root: &Path,
    hooks_path: Option<&str>,
    hook: &[u8],
    event: &str,
) -> Option<(Vec<String>, String)> {
    let path = hooks_path.map(|path| path.trim_end_matches('/'));
    if path.is_some_and(|path| path.ends_with(".husky/_") || path.ends_with(".husky")) {
        let file = format!(".husky/{event}");
        return Some((vec![file.clone()], file));
    }
    if contains(hook, b"lefthook") {
        let found: Vec<String> = LEFTHOOK
            .iter()
            .filter(|name| fs::symlink_metadata(root.join(name)).is_ok())
            .map(|name| (*name).to_owned())
            .collect();
        let named = found
            .first()
            .cloned()
            .unwrap_or_else(|| LEFTHOOK[0].to_owned());
        return Some((found, named));
    }
    if contains(hook, b"pre-commit.com") {
        let file = ".pre-commit-config.yaml".to_owned();
        return Some((vec![file.clone()], file));
    }
    None
}

/// Checks the hooks, and prints the warning `hooks-missing` for each
/// event that does not call the tool. A failure of git counts as a hook
/// that does not call the tool: the folder of the hooks is not known.
pub fn check_hooks(repository: &Repository, output: &mut Output) -> HookState {
    let git = repository.git();
    let root = &repository.root;
    let folder = git.git_path(root, "hooks").ok();
    let hooks_path = git.config_get(root, "core.hooksPath", false).ok().flatten();
    let mut missing = Vec::new();
    for event in EVENTS {
        let needle = format!("{NAME} hook {event}");
        let Some(folder) = &folder else {
            missing.push(event.to_owned());
            output.warning(hooks_missing(event, &format!(".git/hooks/{event}")));
            continue;
        };
        let file = folder.join(event);
        let hook = bytes(&file);
        let found = manager(root, hooks_path.as_deref(), &hook, event);
        let runs = fs::metadata(&file)
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0);
        let called = contains(&hook, needle.as_bytes())
            || found.as_ref().is_some_and(|(files, _)| {
                files
                    .iter()
                    .any(|name| contains(&bytes(&root.join(name)), needle.as_bytes()))
            });
        if runs && called {
            continue;
        }
        let named = found.map_or_else(|| shown_path(root, &file), |(_, named)| named);
        missing.push(event.to_owned());
        output.warning(hooks_missing(event, &named));
    }
    HookState {
        hooks: if missing.is_empty() {
            "installed"
        } else {
            "missing"
        },
        missing,
    }
}
