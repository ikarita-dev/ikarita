//! The check of the hooks (11b, D121): for each event, the hook file of
//! the repository must be a regular file that the user can run, and it,
//! or a configuration file of its hook manager, must call the tool (see
//! `manager::calls`). When an event fails, `map` and `check` print the
//! one short line `hooks-missing` at each run, `hooks` prints the line to
//! add for each event (`hook-line-needed`) and the line that is from an
//! earlier version (`hook-line-old`), and `open` and `share` print
//! nothing (D188). A search of the lines, no parse; each file is read
//! with a limit, never a FIFO or a device.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::install::shown_path;
use super::manager::{
    Manager, calls, config_calls, config_files, has_old_line, read_after_links, recognise,
};
use super::shared::{is_of_repository, shown_folder};
use crate::messages::{EVENTS, hook_line_needed, hook_line_old, hooks_missing};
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

/// An event whose hook does not call the tool: the file that the line
/// to add names, whether it is the file of the pre-commit framework, and
/// whether `hooks` can write the hook (a shared folder of hooks or the
/// folder of the clone, and no script of a hook manager; D188).
struct Missing {
    file: String,
    pre_commit: bool,
    writable: bool,
}

/// What the hook of one event does.
enum Found {
    Calls,
    /// It calls the tool with the line of an earlier version, in this file.
    Old(String, bool),
    Missing(Missing),
}

/// What the check finds: the folder of the hooks that git uses (when git
/// gives it), and for each event, in the order of `EVENTS`, what its
/// hook does. A failure of git counts as a hook that does
/// not call the tool: the folder of the hooks is not known.
fn missing_files(repository: &Repository) -> (Option<PathBuf>, [Found; 4]) {
    let git = repository.git();
    let root = &repository.root;
    let folder = git.git_path(root, "hooks").ok();
    let hooks_path = git.config_get(root, "core.hooksPath", false).ok().flatten();
    let outside = folder.as_deref().is_some_and(|folder| {
        hooks_path.is_none() || is_of_repository(repository, folder).is_ok_and(|inside| !inside)
    });
    let events = EVENTS.map(|event| {
        let Some(folder) = &folder else {
            let file = format!(".git/hooks/{event}");
            return Found::Missing(Missing {
                file,
                pre_commit: false,
                writable: false,
            });
        };
        let file = folder.join(event);
        let hook = read_after_links(&file).unwrap_or_default();
        let manager = manager(hooks_path.as_deref(), &hook);
        let found = manager.map(|manager| (manager, config_files(root, manager, event)));
        let runs = fs::metadata(&file)
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0);
        let named = found.iter().flat_map(|(manager, (files, _))| {
            files
                .iter()
                .filter_map(|name| Some((name, read_after_links(&root.join(name))?)))
                .filter(|(_, bytes)| config_calls(*manager, bytes, event))
        });
        let named: Vec<(&String, Vec<u8>)> = named.collect();
        if runs && (calls(&hook, event) || !named.is_empty()) {
            let own = has_old_line(&hook, event).then(|| shown_path(root, &file));
            let old = own.or_else(|| {
                let old = named.iter().find(|(_, bytes)| has_old_line(bytes, event));
                old.map(|(name, _)| (*name).clone())
            });
            return old.map_or(Found::Calls, |file| {
                Found::Old(file, manager == Some(Manager::PreCommit))
            });
        }
        Found::Missing(Missing {
            pre_commit: manager == Some(Manager::PreCommit),
            writable: outside && manager.is_none(),
            file: found.map_or_else(|| shown_path(root, &file), |(_, (_, named))| named),
        })
    });
    (folder, events)
}

/// For each event, in the order of `EVENTS`: true when its hook calls the
/// tool, as the check of the hooks finds it, with no line printed. The
/// merge setting follows it (11b, "Installing the hooks", step 4).
#[must_use]
pub fn calls_tool(repository: &Repository) -> [bool; 4] {
    missing_files(repository)
        .1
        .map(|found| !matches!(found, Found::Missing(_)))
}

/// How the check of the hooks reports the events whose hook does not
/// call the tool (11b, D188).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    /// One short line for all the events: `map` and `check`.
    Short,
    /// The line to add, for each event: `hooks`.
    Lines,
    /// No line: `open` and `share`.
    Silent,
}

/// Checks the hooks, and reports each event that does not call the tool
/// as `report` says. `home` is the home folder, which the short line
/// writes as `~`.
pub fn check_hooks(
    repository: &Repository,
    output: &mut Output,
    report: Report,
    home: Option<&Path>,
) -> HookState {
    let (folder, found) = missing_files(repository);
    let mut missing = Vec::new();
    let mut short = None;
    for (event, file) in EVENTS.iter().zip(found) {
        let file = match file {
            Found::Calls => continue,
            Found::Old(file, pre_commit) => {
                if report == Report::Lines {
                    output.warning(hook_line_old(event, &file, pre_commit));
                }
                continue;
            }
            Found::Missing(file) => file,
        };
        missing.push((*event).to_owned());
        match report {
            Report::Lines => output.warning(hook_line_needed(event, &file.file, file.pre_commit)),
            Report::Short if short.is_none() => {
                let shown = folder
                    .as_deref()
                    .filter(|_| file.writable)
                    .map(|folder| shown_folder(&repository.root, folder, home));
                short = Some(hooks_missing(shown.as_deref()));
            }
            Report::Short | Report::Silent => {}
        }
    }
    if let Some(notice) = short {
        output.warning(notice);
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
