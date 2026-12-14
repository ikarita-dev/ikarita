//! Installing the hooks and the merge setting (11b, "Installing the
//! hooks"). With `core.hooksPath` the tool writes nothing (D121). A hook
//! that the tool did not write is kept as `before-<name>/<event>` (see
//! `kept`), never deleted. With `--dry-run` it only says what it would do.

use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use super::kept::{keep, old_place};
use super::safe_write::replace_in;
use super::script::{is_script, script};
use crate::commands::SetupAction;
use crate::messages::{
    EVENTS, hook_kept, hook_kept_older, hooks_installed, hooks_not_installed, merge_driver_set,
    system_message,
};
use crate::output::Output;
use crate::repository::Repository;

/// What the installation does with the file of one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The script of the tool is there with the same bytes.
    Nothing,
    /// Write the script (no file, or an older script of the tool).
    Write,
    /// Rename the hook of the repository, then write the script.
    Keep,
}

/// The absolute path of the binary that runs, for the script (11b). With
/// no path, the script has an empty path, and only `PATH` finds the tool.
fn program() -> PathBuf {
    std::env::current_exe()
        .and_then(fs::canonicalize)
        .unwrap_or_default()
}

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
    match git.config_get(root, "core.hooksPath", false) {
        Ok(None) => {}
        Ok(Some(_)) => return actions,
        Err(error) => {
            warn(output, "git config", &error.to_string());
            return actions;
        }
    }
    let Some(folder) = hooks_folder(repository, output, dry_run) else {
        return actions;
    };
    let program = program();
    let mut steps = Vec::new();
    for event in EVENTS {
        let text = script(event, &program);
        let file = folder.join(event);
        let step = match fs::symlink_metadata(&file) {
            Err(_) => Step::Write,
            Ok(meta) if meta.is_file() => match fs::read(&file) {
                Ok(bytes) if bytes == text => Step::Nothing,
                Ok(bytes) if is_script(&bytes) => Step::Write,
                _ => Step::Keep,
            },
            Ok(_) => Step::Keep,
        };
        // A hook that an earlier version kept as `<event>.before-<name>`.
        let old = old_place(&folder, event);
        let migrate = fs::symlink_metadata(&old).is_ok();
        let step = if migrate && step == Step::Nothing {
            Step::Write
        } else {
            step
        };
        steps.push((event, step, migrate, text, file));
    }
    let mut installed = false;
    let mut kept = Vec::new();
    let mut older = Vec::new();
    for (event, step, migrate, text, file) in &steps {
        if *step == Step::Nothing {
            continue;
        }
        if !dry_run {
            match write_hook(&folder, file, event, text, *migrate, *step == Step::Keep) {
                Ok(moved) => older.extend(moved.into_iter().map(|path| (*event, path))),
                Err(error) => {
                    warn(output, &shown_path(root, file), &system_message(&error));
                    continue;
                }
            }
        }
        installed = true;
        if *step == Step::Keep || *migrate {
            kept.push(*event);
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
    if merge_setting(repository, output, dry_run) {
        actions.push(action("merge-driver-set", done));
    }
    actions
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
/// hooks, mode 755, renamed onto the file. First a hook that an earlier
/// version kept, and a hook of the repository, move to the kept place
/// (`kept`). Gives the older kept hooks that moved to `<event>.<n>`.
fn write_hook(
    folder: &Path,
    file: &Path,
    event: &str,
    text: &[u8],
    migrate: bool,
    keep_it: bool,
) -> std::io::Result<Vec<PathBuf>> {
    let mut older = Vec::new();
    if migrate {
        older.extend(keep(folder, &old_place(folder, event), event)?);
    }
    if keep_it {
        older.extend(keep(folder, file, event)?);
    }
    replace_in(folder, file, text, 0o755)?;
    Ok(older)
}

/// Sets the merge setting of the clone (11d) when a value is different,
/// and prints its line. True when it changed (or would change) a value.
fn merge_setting(repository: &Repository, output: &mut Output, dry_run: bool) -> bool {
    let git = repository.git();
    let root = &repository.root;
    let values = [
        (
            format!("merge.{NAME}.name"),
            format!("{NAME}: keep this page; the hook makes the map again"),
        ),
        (format!("merge.{NAME}.driver"), "true".to_owned()),
    ];
    let mut changed = false;
    for (key, value) in &values {
        match git.config_get(root, key, true) {
            Ok(Some(found)) if found == *value => continue,
            Ok(_) => {}
            Err(error) => {
                output.warning(hooks_not_installed("git config", &error.to_string()));
                return changed;
            }
        }
        if !dry_run && let Err(error) = git.config_set_local(root, key, value) {
            output.warning(hooks_not_installed("git config", &error.to_string()));
            return changed;
        }
        changed = true;
    }
    if changed && !dry_run {
        output.note(merge_driver_set());
    }
    changed
}
