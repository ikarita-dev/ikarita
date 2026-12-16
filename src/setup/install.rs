//! Installing the hooks and the merge setting (11b, "Installing the
//! hooks"). With `core.hooksPath` the tool writes no hook (D121). The
//! script of a known hook manager stays (see `manager`). Another hook
//! that the tool did not write is kept as `before-<name>/<event>` (see
//! `kept`), never deleted. One installation at a time (see `lock`). With
//! `--dry-run` it only says what it would do. The merge setting follows
//! the hooks that call the tool (see `driver`).

use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use super::driver::merge_setting;
use super::kept::{set_aside, write_with_kept};
use super::lock::{InstallLock, lock_path, take};
use super::plan::{Step, plan_with, program};
use super::probe::calls_tool;
use super::safe_write::replace_in;
use super::script::{ScriptOf, script};
use crate::commands::SetupAction;
use crate::messages::{
    EVENTS, hook_kept, hook_kept_older, hooks_installed, hooks_not_installed, system_message,
};
use crate::output::Output;
use crate::repository::Repository;

/// The path of a file of the hooks for a message: from the root when it
/// is inside the worktree, else absolute (10a).
#[must_use]
pub fn shown_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Installs the hooks and the merge setting. Gives the actions of the
/// setup, in the order of 11b, `done` false with `dry_run`. Prints the
/// lines of the setup (not with `dry_run`) and the warning
/// `hooks-not-installed` of a write that fails.
pub fn install(repository: &Repository, output: &mut Output, dry_run: bool) -> Vec<SetupAction> {
    let git = repository.git();
    let root = &repository.root;
    let mut actions = Vec::new();
    let warn = |output: &mut Output, path: &str, message: &str| {
        output.warning(hooks_not_installed(path, message));
    };
    // The lock is held to the end of the installation (11b).
    let _lock = if dry_run {
        None
    } else {
        match take_lock(repository, output) {
            Some(lock) => Some(lock),
            None => return actions,
        }
    };
    let hooks_path = match git.config_get(root, "core.hooksPath", false) {
        Ok(hooks_path) => hooks_path,
        Err(error) => {
            warn(output, "git config", &error.to_string());
            return actions;
        }
    };
    let program = program();
    // With `core.hooksPath` the tool writes no hook (step 1).
    let folder = match hooks_path {
        None => hooks_folder(repository, output, dry_run),
        Some(_) => None,
    };
    let planned = folder.map_or([false; 4], |folder| {
        let to = Target {
            folder: &folder,
            program: &program,
            text_of: script,
        };
        write_hooks(repository, output, dry_run, &to, &mut actions)
    });
    // Step 4: the merge setting when each hook calls the tool. With
    // `--dry-run`, a script that would be written counts.
    let calls = calls_tool(repository);
    let wanted = (0..4).all(|index| calls[index] || (dry_run && planned[index]));
    if let Some(code) = merge_setting(repository, output, dry_run, wanted, &program) {
        actions.push(action(code, !dry_run));
    }
    actions
}

/// The lock of the installation (11b): `None` after the warning
/// `hooks-not-installed` when it cannot be taken.
pub(super) fn take_lock(repository: &Repository, output: &mut Output) -> Option<InstallLock> {
    let root = &repository.root;
    let warn = |output: &mut Output, path: &str, message: &str| {
        output.warning(hooks_not_installed(path, message));
    };
    let path = match repository.git().common_dir(root) {
        Ok(common) => lock_path(&common),
        Err(error) => {
            warn(output, "git rev-parse", &error.to_string());
            return None;
        }
    };
    match take(&path) {
        Ok(Some(lock)) => Some(lock),
        Ok(None) => {
            let message = format!("another run of {NAME} holds this lock");
            warn(output, &shown_path(root, &path), &message);
            None
        }
        Err(error) => {
            warn(output, &shown_path(root, &path), &system_message(&error));
            None
        }
    }
}

/// Where step 3 writes: the folder of the hooks, the binary that the
/// scripts name, and the script of each event for it.
pub(super) struct Target<'a> {
    pub folder: &'a Path,
    pub program: &'a Path,
    pub text_of: ScriptOf,
}

/// Step 3 and its lines: the script of each event. Gives, for each event
/// of `EVENTS`, true when its script is there or written (or would be).
pub(super) fn write_hooks(
    repository: &Repository,
    output: &mut Output,
    dry_run: bool,
    to: &Target,
    actions: &mut Vec<SetupAction>,
) -> [bool; 4] {
    let (folder, program) = (to.folder, to.program);
    let root = &repository.root;
    let warn = |output: &mut Output, path: &str, message: &str| {
        output.warning(hooks_not_installed(path, message));
    };
    let mut scripts = [false; 4];
    let mut installed = false;
    let mut kept = Vec::new();
    let mut older = Vec::new();
    let mut older_planned = 0;
    for (index, planned) in EVENTS
        .map(|event| plan_with(folder, event, program, to.text_of))
        .into_iter()
        .enumerate()
    {
        let event = planned.event;
        match planned.step {
            Step::Nothing => scripts[index] = true,
            Step::Manager(false) => {}
            Step::Manager(true) if dry_run => older_planned += 1,
            Step::Manager(true) => match set_aside(folder, event) {
                Ok(path) => older.push((event, path)),
                Err(error) => warn(
                    output,
                    &shown_path(root, &planned.file),
                    &system_message(&error),
                ),
            },
            Step::Write | Step::Keep => {
                let keep_it = planned.step == Step::Keep;
                if !dry_run {
                    let file = &planned.file;
                    match write_hook(folder, file, event, &planned.text, planned.migrate, keep_it) {
                        Ok(moved) => older.extend(moved.into_iter().map(|path| (event, path))),
                        Err(error) => {
                            warn(output, &shown_path(root, file), &system_message(&error));
                            continue;
                        }
                    }
                }
                installed = true;
                scripts[index] = true;
                if keep_it || planned.migrate {
                    kept.push(event);
                }
            }
        }
    }
    let done = !dry_run;
    if installed {
        if done {
            output.note(hooks_installed());
        }
        actions.push(action("hooks-installed", done));
    }
    for event in kept {
        if done {
            output.note(hook_kept(event));
        }
        actions.push(action("hook-kept", done));
    }
    for (event, path) in older {
        output.note(hook_kept_older(event, &shown_path(root, &path)));
        actions.push(action("hook-kept-older", done));
    }
    for _ in 0..older_planned {
        actions.push(action("hook-kept-older", done));
    }
    scripts
}

fn action(code: &'static str, done: bool) -> SetupAction {
    SetupAction {
        action: code,
        path: None,
        done,
    }
}

/// The folder of the hooks of the clone: `<common git dir>/hooks`, with
/// no symbolic link resolved. A link, a file, or a folder that is not the
/// one that git names (`--git-path hooks`, after links) gets no write:
/// the warning `hooks-not-installed`. A missing folder is made.
fn hooks_folder(repository: &Repository, output: &mut Output, dry_run: bool) -> Option<PathBuf> {
    let git = repository.git();
    let root = &repository.root;
    let warn = |output: &mut Output, path: &str, message: &str| {
        output.warning(hooks_not_installed(path, message));
    };
    let (common, named) = match (git.common_dir(root), git.git_path(root, "hooks")) {
        (Ok(common), Ok(named)) => (common, named),
        (Err(error), _) | (_, Err(error)) => {
            warn(output, "git rev-parse", &error.to_string());
            return None;
        }
    };
    let folder = common.join("hooks");
    let shown = shown_path(root, &folder);
    match fs::symlink_metadata(&folder) {
        Ok(meta) if meta.is_symlink() => {
            warn(output, &shown, "it is a symbolic link");
            return None;
        }
        Ok(meta) if !meta.is_dir() => {
            warn(output, &shown, "it is not a folder");
            return None;
        }
        Ok(_) => {}
        Err(_) if dry_run => return Some(folder),
        Err(_) => {
            if let Err(error) = fs::create_dir(&folder) {
                warn(output, &shown, &system_message(&error));
                return None;
            }
        }
    }
    let expected = fs::canonicalize(&common).map(|common| common.join("hooks"));
    if fs::canonicalize(&named).ok() != expected.ok() {
        warn(output, &shown, "it is a symbolic link");
        return None;
    }
    Some(folder)
}

/// Writes the script of one event: a temporary file in the folder of the
/// hooks, mode 755, renamed onto the file, after the moves of the kept
/// hooks (`kept`). Gives the older kept hooks that moved to `<event>.<n>`.
fn write_hook(
    folder: &Path,
    file: &Path,
    event: &str,
    text: &[u8],
    migrate: bool,
    keep_it: bool,
) -> std::io::Result<Vec<PathBuf>> {
    let write = |folder: &Path, file: &Path, text: &[u8]| replace_in(folder, file, text, 0o755);
    write_with_kept(folder, file, event, text, migrate, keep_it, &write)
}
