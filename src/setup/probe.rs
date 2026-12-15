//! The check of the hooks (11b, D121): for each event, the hook file of
//! the repository must be a regular file that the user can run, and it,
//! or a configuration file of its hook manager, must call the tool (see
//! `manager::calls`). Each event that fails gives the warning
//! `hooks-missing`, at each run. A search of the lines, no parse; each
//! file is read with a limit, never a FIFO or a device.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::install::shown_path;
use super::manager::{Manager, calls, config_calls, config_files, read_after_links, recognise};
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

/// The manager of the hook file: husky by the value of `core.hooksPath`,
/// else by the marker of its script (11b).
fn manager(hooks_path: Option<&str>, hook: &[u8]) -> Option<Manager> {
    let path = hooks_path.map(|path| path.trim_end_matches('/'));
    if path.is_some_and(|path| path.ends_with(".husky/_") || path.ends_with(".husky")) {
        return Some(Manager::Husky);
    }
    recognise(hook)
}

/// For each event, in the order of `EVENTS`: `None` when its hook calls
/// the tool, else the file that the warning `hooks-missing` names and
/// whether it is the file of the pre-commit framework. A
/// failure of git counts as a hook that does not call the tool: the
/// folder of the hooks is not known.
fn missing_files(repository: &Repository) -> [Option<(String, bool)>; 4] {
    let git = repository.git();
    let root = &repository.root;
    let folder = git.git_path(root, "hooks").ok();
    let hooks_path = git.config_get(root, "core.hooksPath", false).ok().flatten();
    EVENTS.map(|event| {
        let Some(folder) = &folder else {
            return Some((format!(".git/hooks/{event}"), false));
        };
        let file = folder.join(event);
        let hook = read_after_links(&file).unwrap_or_default();
        let manager = manager(hooks_path.as_deref(), &hook);
        let found = manager.map(|manager| (manager, config_files(root, manager, event)));
        let runs = fs::metadata(&file)
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0);
        let called = calls(&hook, event)
            || found.as_ref().is_some_and(|(manager, (files, _))| {
                files.iter().any(|name| {
                    read_after_links(&root.join(name))
                        .is_some_and(|bytes| config_calls(*manager, &bytes, event))
                })
            });
        if runs && called {
            return None;
        }
        let pre_commit = manager == Some(Manager::PreCommit);
        let named = found.map_or_else(|| shown_path(root, &file), |(_, (_, named))| named);
        Some((named, pre_commit))
    })
}

/// For each event, in the order of `EVENTS`: true when its hook calls the
/// tool, as the check of the hooks finds it, with no line printed. The
/// merge setting follows it (11b, "Installing the hooks", step 4).
#[must_use]
pub fn calls_tool(repository: &Repository) -> [bool; 4] {
    missing_files(repository).map(|missing| missing.is_none())
}

/// Checks the hooks, and prints the warning `hooks-missing` for each
/// event that does not call the tool.
pub fn check_hooks(repository: &Repository, output: &mut Output) -> HookState {
    let mut missing = Vec::new();
    for (event, file) in EVENTS.iter().zip(missing_files(repository)) {
        if let Some((file, pre_commit)) = file {
            missing.push((*event).to_owned());
            output.warning(hooks_missing(event, &file, pre_commit));
        }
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
