//! The parts of `map` that come with freshness (10b, steps 2, 8 and 9;
//! 11b, 11c, 11d): the setup of the first map, the note `version-raised`
//! with the change of the CI job file, and the repair of a conflict in the
//! map folder.

use ikarita_core::{MapFile, map_folder};
use ikarita_model::Map;

use super::{SetupAction, add_map};
use crate::errors::ErrorMessage;
use crate::messages::{
    Notice, ci_job_not_release, ci_job_not_written, ci_job_written, conflicts_resolved,
    hooks_skipped_ci, of_git, skill_installed, skill_updated, version_raised, write_failed,
};
use crate::output::Output;
use crate::repository::Repository;
use crate::setup::ci_job::{JobFile, go_mod_of, job_path, job_text, raise_version, write_job};
use crate::setup::{HookState, Report, check_hooks, in_ci, install};
use crate::skill::at_map::{Done, skill_at_map};
use crate::skill::home;
use std::ffi::OsString;
use std::path::Path;

use super::Run;

/// What the setup of the first map did.
pub struct FirstSetup {
    pub actions: Vec<SetupAction>,
    pub hooks: HookState,
    /// True when the CI job file was written (or would be, with
    /// `--dry-run`).
    pub job_written: bool,
}

/// The setup of the first map (11b, "The first map in a repository"):
/// the hooks, the merge setting and the check of the hooks (in CI only the
/// line `hooks-skipped-ci`), then the CI job file: a build from source
/// (`release` false) writes none (11c, "The builds"). With `dry_run`, the
/// actions with `done` false, no line and no write.
pub fn first_setup(
    repository: &Repository,
    env: &[(OsString, OsString)],
    (version, release): (&str, bool),
    map: &Map,
    output: &mut Output,
    dry_run: bool,
) -> FirstSetup {
    let done = !dry_run;
    let (mut actions, hooks) = if in_ci(env) {
        if done {
            output.note(hooks_skipped_ci());
        }
        let skipped = SetupAction {
            action: "hooks-skipped-ci",
            path: None,
            done,
        };
        (vec![skipped], HookState::not_checked())
    } else {
        let actions = install(repository, output, dry_run);
        let hooks = if dry_run {
            HookState::not_checked()
        } else {
            let home = home(env, &repository.root);
            check_hooks(repository, output, Report::Short, home.as_deref())
        };
        (actions, hooks)
    };
    let job_written = if release {
        job_setup(repository, version, map, output, dry_run, &mut actions)
    } else {
        let path = job_path();
        if done {
            output.note(ci_job_not_release(&path));
        }
        actions.push(SetupAction {
            action: "ci-job-not-written",
            path: Some(path),
            done,
        });
        false
    };
    FirstSetup {
        actions,
        hooks,
        job_written,
    }
}

/// The CI job file of a setup: the first map, or the first map of a
/// release build after a build from source (11c, "The builds"). It is
/// written only when no file has its path. Its action goes into
/// `actions`; true when it was written (or would be, with `dry_run`).
pub fn job_setup(
    repository: &Repository,
    version: &str,
    map: &Map,
    output: &mut Output,
    dry_run: bool,
    actions: &mut Vec<SetupAction>,
) -> bool {
    let root = &repository.root;
    let path = job_path();
    let text = job_text(version, go_mod_of(root, map).as_deref());
    let mut job_written = false;
    let job = match write_job(root, &text, dry_run) {
        Ok(JobFile::Written) => {
            job_written = true;
            Some(("ci-job-written", ci_job_written(&path)))
        }
        Ok(JobFile::NotWritten) => Some(("ci-job-not-written", ci_job_not_written(&path))),
        Ok(JobFile::Same) => None,
        Err(error) => {
            // A failure of a step of the setup is a warning (11b).
            let failed = write_failed(&path, &error);
            output.warning(Notice {
                code: failed.code,
                message: failed.message,
            });
            None
        }
    };
    if let Some((code, line)) = job {
        if !dry_run {
            output.note(line);
        }
        actions.push(SetupAction {
            action: code,
            path: Some(path),
            done: !dry_run,
        });
    }
    job_written
}

/// The map has a newer version (11c): the line of the version of the CI
/// job file changes, and the note `version-raised`. True when the CI job
/// file changed.
///
/// # Errors
///
/// `write-failed` for the CI job file.
pub fn raise(
    repository: &Repository,
    tool: &str,
    old: &str,
    output: &mut Output,
) -> Result<bool, ErrorMessage> {
    let changed =
        raise_version(&repository.root, tool).map_err(|error| write_failed(&job_path(), &error))?;
    output.note(version_raised(tool, old));
    Ok(changed)
}

/// The repair of a conflict (10b, step 9; 11d): when a path in the map
/// folder is unmerged, the map goes into the index with "the paths that
/// the tool adds", and the note `conflicts-resolved`. True when it did.
///
/// # Errors
///
/// `git-failed`.
pub fn resolve_conflicts(
    repository: &Repository,
    files: &[MapFile],
    output: &mut Output,
) -> Result<bool, ErrorMessage> {
    let unmerged = repository
        .git()
        .has_unmerged(&repository.root, &map_folder())
        .map_err(|error| of_git(&error))?;
    if !unmerged {
        return Ok(false);
    }
    add_map(repository, None, files)?;
    // A description file with a conflict stopped the map before this, so
    // here a person resolved each one.
    let git = repository.git();
    let descriptions: Vec<String> = git
        .index_paths(&repository.root, None, &crate::description_file::folder())
        .map_err(|error| of_git(&error))?
        .into_iter()
        .filter(|path| git.has_unmerged(&repository.root, path).unwrap_or(false))
        .filter(|path| repository.root.join(path).is_file())
        .collect();
    git.add_paths(&repository.root, None, &descriptions, &[])
        .map_err(|error| of_git(&error))?;
    output.note(conflicts_resolved());
    Ok(true)
}

/// The skill at `map` (15, D327): the first map installs it, each map
/// updates an older skill of the tool. One note for the installed paths,
/// one for each older version; a failed write is a warning and never
/// changes the exit code. Each written target is an action of `setup`.
pub fn skill_setup(run: &mut Run, first: bool, actions: &mut Vec<SetupAction>) {
    let done = skill_at_map(run.env, run.folder, run.version, first);
    let home = home(run.env, run.folder);
    let installed: Vec<&Path> = done
        .iter()
        .filter_map(|item| match item {
            Done::Installed(path) => Some(path.as_path()),
            _ => None,
        })
        .collect();
    if !installed.is_empty() {
        run.output
            .note(skill_installed(&installed, home.as_deref()));
    }
    let mut befores: Vec<&str> = done
        .iter()
        .filter_map(|item| match item {
            Done::Updated { before, .. } => Some(before.as_str()),
            _ => None,
        })
        .collect();
    befores.dedup();
    for before in befores {
        let paths: Vec<&Path> = done
            .iter()
            .filter_map(|item| match item {
                Done::Updated { path, before: b } if b == before => Some(path.as_path()),
                _ => None,
            })
            .collect();
        run.output
            .note(skill_updated(before, run.version, &paths, home.as_deref()));
    }
    for item in &done {
        let (action, path) = match item {
            Done::Installed(path) => ("skill-installed", path),
            Done::Updated { path, .. } => ("skill-updated", path),
            Done::Failed { message, .. } => {
                run.output.warning(Notice {
                    code: "skill-write-failed",
                    message: message.clone(),
                });
                continue;
            }
        };
        actions.push(SetupAction {
            action,
            path: Some(path.to_string_lossy().into_owned()),
            done: true,
        });
    }
}
